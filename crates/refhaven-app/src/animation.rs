//! Animated board images, played on Rune's own clock.
//!
//! Rune keeps an animation's frames and their timing to itself. Its `ImageAtlas` is the one way
//! to them: placing an image at a time picks the frame that shows then and says when the next
//! is due, and draining the atlas's uploads hands over a frame's texels when it is a new one.
//! Each animated image in view gets an atlas of its own here, used for nothing else.

use std::collections::HashMap;

use refhaven_scene::BlobHash;
use rune::image::pixels::{Backing, ImageAtlas};
use rune::{Image, ImageFilter};

use crate::mips::Level;

/// The frame an animated image shows.
pub(crate) struct Frame {
    /// A number no other frame has had, for the pass to tell a new one by. Never 0.
    pub(crate) serial: u64,
    pub(crate) level: Level,
}

/// One animation, from the moment its image came into view.
struct Player {
    atlas: ImageAtlas,
    frame: Option<Frame>,
}

impl Player {
    fn new() -> Self {
        let mut atlas = ImageAtlas::default();
        // Without this the atlas keeps a copy of every frame it places.
        atlas.set_backing(Backing::Gpu);
        Self { atlas, frame: None }
    }

    /// Plays up to `now`. Returns the frame if it is a new one, and when the next is due: never,
    /// for an animation that has stopped.
    fn advance(&mut self, image: &Image, now: f64) -> (Option<Level>, Option<f64>) {
        // The nearest filter asks for the image's largest level whatever size it draws at. The
        // pass makes the smaller ones itself.
        let placed = self.atlas.place_at_filtered(
            image.pixels(),
            [1.0, 1.0],
            Some(now),
            ImageFilter::Nearest,
        );
        let Some((placed, next)) = placed else {
            return (None, None);
        };
        // Rune decodes an animation's frames to the texels a `Level` holds.
        debug_assert!(placed.premultiplied);
        let mut new = None;
        self.atlas
            .drain_page_uploads(placed.page, false, |_, _, width, height, texels| {
                new = Some(Level {
                    width,
                    height,
                    texels: texels.to_vec(),
                });
            });
        (new, next)
    }
}

/// The animations of the board's images in view.
#[derive(Default)]
pub(crate) struct Playback {
    players: HashMap<BlobHash, Player>,
    /// How many frames have been shown, the last one's serial.
    frames: u64,
}

impl Playback {
    /// Plays the animated images in `shown` up to `now`, and forgets every other, which starts
    /// over when it is next in view. Returns whether any shows a new frame, and when the next
    /// frame of any is due.
    pub(crate) fn advance(&mut self, now: f64, shown: &[(BlobHash, Image)]) -> (bool, Option<f64>) {
        self.players
            .retain(|blob, _| shown.iter().any(|(shown, _)| shown == blob));
        let (mut changed, mut due) = (false, None::<f64>);
        for (blob, image) in shown {
            let player = self.players.entry(*blob).or_insert_with(Player::new);
            let (new, next) = player.advance(image, now);
            if let Some(level) = new {
                self.frames += 1;
                player.frame = Some(Frame {
                    serial: self.frames,
                    level,
                });
                changed = true;
            }
            due = match (due, next) {
                (Some(due), Some(next)) => Some(due.min(next)),
                (due, next) => due.or(next),
            };
        }
        (changed, due)
    }

    /// The frame the animated image of `blob` shows, if it is in view.
    pub(crate) fn frame(&self, blob: &BlobHash) -> Option<&Frame> {
        self.players.get(blob)?.frame.as_ref()
    }
}
