use std::fs::{self, OpenOptions};
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use image::{ImageFormat, ImageReader, Limits};
use refhaven_scene::BlobHash;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::CoreError;

pub const MAX_IMAGE_BYTES: usize = 50 * 1024 * 1024;

/// The largest image `Image::decoded` decodes: 65,535 px a side and a gibibyte of pixels in
/// memory. A larger one counts as undecodable.
const MAX_DECODED_SIDE: u32 = 65_535;
const MAX_DECODED_BYTES: u64 = 1 << 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ImageMime {
    Png,
    Jpeg,
    Webp,
    Gif,
}

impl ImageMime {
    const ALL: [Self; 4] = [Self::Png, Self::Jpeg, Self::Webp, Self::Gif];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Gif => "image/gif",
        }
    }

    const fn from_format(format: ImageFormat) -> Option<Self> {
        match format {
            ImageFormat::Png => Some(Self::Png),
            ImageFormat::Jpeg => Some(Self::Jpeg),
            ImageFormat::WebP => Some(Self::Webp),
            ImageFormat::Gif => Some(Self::Gif),
            _ => None,
        }
    }
}

impl FromStr for ImageMime {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|mime| mime.as_str() == s)
            .ok_or_else(|| CoreError::Parse(format!("unknown image mime type {s:?}")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlobInfo {
    pub hash: BlobHash,
    pub mime: ImageMime,
    pub byte_size: u32,
    pub width: u32,
    pub height: u32,
}

/// Bytes that passed inspection, paired with the facts read from them.
#[derive(Clone, Copy)]
pub(crate) struct Image<'a> {
    bytes: &'a [u8],
    info: BlobInfo,
}

impl<'a> Image<'a> {
    /// Checks the size and the header. The pixels stay unread, so bytes that pass can still
    /// hold pixel data no decoder accepts.
    pub(crate) fn inspect(bytes: &'a [u8]) -> Result<Self, CoreError> {
        let byte_size = match u32::try_from(bytes.len()) {
            Ok(size) if bytes.len() <= MAX_IMAGE_BYTES => size,
            _ => {
                return Err(CoreError::ImageTooLarge {
                    byte_size: bytes.len(),
                    max_bytes: MAX_IMAGE_BYTES,
                });
            }
        };
        let format =
            image::guess_format(bytes).map_err(|e| CoreError::InvalidImage(e.to_string()))?;
        let mime = ImageMime::from_format(format).ok_or_else(|| {
            CoreError::InvalidImage(format!("{format:?} is not a supported format"))
        })?;
        let (width, height) = ImageReader::with_format(Cursor::new(bytes), format)
            .into_dimensions()
            .map_err(|e| CoreError::InvalidImage(e.to_string()))?;
        if width == 0 || height == 0 {
            return Err(CoreError::InvalidImage("image has no pixels".to_owned()));
        }
        let info = BlobInfo {
            hash: BlobHash::from_bytes(Sha256::digest(bytes).into()),
            mime,
            byte_size,
            width,
            height,
        };
        Ok(Self { bytes, info })
    }

    /// Like `inspect`, and also decodes the pixels, so damaged pixel data is turned away.
    pub(crate) fn decoded(bytes: &'a [u8]) -> Result<Self, CoreError> {
        let image = Self::inspect(bytes)?;
        let mut reader = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| CoreError::InvalidImage(e.to_string()))?;
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_DECODED_SIDE);
        limits.max_image_height = Some(MAX_DECODED_SIDE);
        limits.max_alloc = Some(MAX_DECODED_BYTES);
        reader.limits(limits);
        reader
            .decode()
            .map_err(|e| CoreError::InvalidImage(e.to_string()))?;
        Ok(image)
    }

    pub(crate) const fn info(&self) -> BlobInfo {
        self.info
    }
}

/// Originals stored byte-exact at `<root>/<first two hex digits>/<sha256 hex>`.
#[derive(Debug, Clone)]
pub(crate) struct BlobStore {
    root: PathBuf,
}

impl BlobStore {
    pub(crate) const fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub(crate) fn blob_path(&self, hash: BlobHash) -> PathBuf {
        self.root.join(hash.prefix()).join(hash.to_hex())
    }

    pub(crate) fn read_blob(&self, hash: BlobHash) -> Result<Vec<u8>, CoreError> {
        fs::read(self.blob_path(hash)).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => CoreError::BlobMissing(hash),
            _ => error.into(),
        })
    }

    /// Stores the image unless its hash is already on disk, and answers whether it wrote a new
    /// file. A crash leaves at most a `.tmp` file beside the blobs, never a partial blob.
    pub(crate) fn put(&self, image: &Image<'_>) -> Result<bool, CoreError> {
        let hash = image.info.hash;
        let path = self.blob_path(hash);
        if path.is_file() {
            return Ok(false);
        }
        let dir = self.root.join(hash.prefix());
        fs::create_dir_all(&dir)?;
        let temp = dir.join(format!(".{hash}.{}.tmp", Uuid::new_v4()));
        let written = write_new(&temp, image.bytes).and_then(|()| fs::rename(&temp, &path));
        if written.is_err() {
            fs::remove_file(&temp).ok();
        }
        written?;
        Ok(true)
    }

    /// Deletes a blob `put` wrote for a write that then failed. A file it cannot delete is
    /// reused by the next save of the same bytes.
    pub(crate) fn discard(&self, hash: BlobHash) {
        fs::remove_file(self.blob_path(hash)).ok();
    }
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
