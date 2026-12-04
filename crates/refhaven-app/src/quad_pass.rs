//! Board images drawn by the GPU: each decoded image is one textured quad in a `wgpu` pass of the
//! app's own, recorded inside Rune's pass at an effect slot. A quad carries its turn, flips, crop,
//! opacity and grayscale, so no image needs an offscreen layer.
//!
//! Each texture holds one `Source`: a blob's pixels with every mip level, or only the part of
//! them a crop keeps, so that no level of a cropped image blends in what the crop cut away. An
//! animated image's textures are made again for each frame the app's `Playback` shows.
//!
//! The view and the pass agree through the canvas's visible items in paint order. The view splits
//! them into `Layer`s and mounts one effect slot per run of images, whose payload is the run's
//! range of those items. The pass draws the images in that range, so a note between two images
//! still paints between them.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use refhaven_scene::{
    BlobHash, Camera, CanvasItem, CanvasItemKind, Interaction, NormalizedRect, Obb,
    uncropped_world_box, world_to_screen,
};
use rune::compose::{Compositor, DeviceKey, Frame};
use rune::render::EffectSite;
use rune::{Anim, El, Image, wgpu};

use crate::animation;
use crate::app::{AppState, ViewMode};
use crate::mips::{Level, Part};

/// How far past the window's edges items still mount, so a pan doesn't reveal empty space.
pub(crate) const CULL_MARGIN_PX: f32 = 96.0;
/// The mark of the effect slots the pass draws into.
const SLOT: u32 = 1;
/// How much of its opacity the whole image keeps behind the part a crop shows, while cropping.
const GHOST_OPACITY: f32 = 0.3;
/// The UVs of a whole texture, at its top-left and bottom-right corners.
const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// One step of the canvas's paint order.
pub(crate) enum Layer<'a> {
    /// A run of decoded images, as a range of the visible items, drawn in one effect slot.
    Images(Range<usize>),
    /// A note, or an image with no pixels to show, that Rune draws as an element.
    Element(&'a CanvasItem),
}

/// Splits the visible items, bottom first, into the fewest layers that keep their paint order.
pub(crate) fn layers<'a>(s: &AppState, visible: &[&'a CanvasItem]) -> Vec<Layer<'a>> {
    let mut layers = Vec::new();
    for (index, item) in visible.iter().enumerate() {
        match (decoded(s, item).is_some(), layers.last_mut()) {
            (true, Some(Layer::Images(run))) => run.end = index + 1,
            (true, _) => layers.push(Layer::Images(index..index + 1)),
            (false, _) => layers.push(Layer::Element(item)),
        }
    }
    layers
}

/// The effect slot for the images in `run`, over the whole canvas. `layer` is its place among the
/// canvas's layers. Runs join and split as images decode, so a slot comes and goes at once: one
/// that faded would dim images already on screen.
pub(crate) fn slot(layer: usize, run: Range<usize>) -> El {
    rune::effect(SLOT)
        .key(format!("images-{layer}"))
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .transition_motion(Anim::INSTANT, Anim::INSTANT)
        .effect_data([run.start as f32, run.len() as f32, 0.0, 0.0])
}

/// The blob an image item shows and its pixels, once they are decoded.
fn decoded<'a>(s: &'a AppState, item: &CanvasItem) -> Option<(BlobHash, &'a Image)> {
    let CanvasItemKind::Image { ref_id, .. } = item.kind else {
        return None;
    };
    s.blob_for(ref_id)
        .filter(|(_, image)| image.is_ready() && image.error().is_none())
}

/// What a quad samples: a blob's pixels, or only the part of them a crop keeps.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Source {
    blob: BlobHash,
    /// The crop's x, y, width and height, as their bits.
    crop: Option<[u32; 4]>,
}

impl Source {
    /// What `item`, an image of `blob`, draws from. One being cropped draws from the whole
    /// picture, as its ghost does: its crop changes with every move of a handle.
    fn of(blob: BlobHash, item: &CanvasItem, cropping: bool) -> Self {
        let crop = match item.kind {
            CanvasItemKind::Image { crop, .. } if !cropping => crop,
            _ => None,
        };
        Self {
            blob,
            crop: crop.map(|crop| [crop.x, crop.y, crop.w, crop.h].map(f32::to_bits)),
        }
    }

    fn crop(&self) -> Option<NormalizedRect> {
        let [x, y, w, h] = self.crop?.map(f32::from_bits);
        Some(NormalizedRect { x, y, w, h })
    }
}

/// One image as the pass draws it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Quad {
    /// The box's center and half its size, in points from the canvas's top-left corner.
    center: [f32; 2],
    half: [f32; 2],
    /// The source's UVs at the box's top-left and bottom-right corners. A flip swaps an axis.
    uv: [f32; 4],
    /// The cosine and sine of the box's turn.
    turn: [f32; 2],
    opacity: f32,
    /// Bit 0 (1): grayscale. Bit 1 (2): sample mip 0 (live crop preview over whole image).
    flags: f32,
}

const FLAG_GRAYSCALE: u32 = 1;
const FLAG_SAMPLE_MIP0: u32 = 2;

/// Where a slot sits in the pass it draws into, and how that pass wants its colors.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Place {
    /// The canvas's top-left corner in the pass's target, in pixels.
    origin: [f32; 2],
    /// The target's size in pixels.
    size: [f32; 2],
    /// Pixels per point.
    scale: f32,
    /// 1 when the pass blends sRGB-encoded colors, 0 when it blends linear light.
    encoded: f32,
}

/// The quads that draw an image item: its box, over the dimmed whole image while it is cropped.
/// `shows` is the part of its texture the box shows, as UVs before any flip.
fn push_quads(
    quads: &mut Vec<Quad>,
    item: &CanvasItem,
    camera: Camera,
    cropping: bool,
    shows: [f32; 4],
) {
    let CanvasItemKind::Image {
        flip_x,
        flip_y,
        grayscale,
        opacity,
        ..
    } = item.kind
    else {
        return;
    };
    let quad = |frame: Obb, [u0, v0, u1, v1]: [f32; 4], opacity: f32, sample_mip0: bool| {
        let center = world_to_screen(camera, frame.center);
        let (sin, cos) = frame.rotation.0.sin_cos();
        let (u, v) = (ends(u0, u1, flip_x), ends(v0, v1, flip_y));
        let mut flags = 0u32;
        if grayscale {
            flags |= FLAG_GRAYSCALE;
        }
        if sample_mip0 {
            flags |= FLAG_SAMPLE_MIP0;
        }
        Quad {
            center: [center.x, center.y],
            half: [
                (frame.width * camera.zoom / 2.0) as f32,
                (frame.height * camera.zoom / 2.0) as f32,
            ],
            uv: [u.0, v.0, u.1, v.1],
            turn: [cos as f32, sin as f32],
            opacity,
            flags: flags as f32,
        }
    };
    if cropping && let Some(whole) = uncropped_world_box(item) {
        quads.push(quad(whole, WHOLE, opacity * GHOST_OPACITY, false));
    }
    let live_crop_preview = cropping && shows != WHOLE;
    quads.push(quad(item.obb(), shows, opacity, live_crop_preview));
}

/// Where a span of the source starts and ends across its box: backwards when flipped.
fn ends(from: f32, to: f32, flipped: bool) -> (f32, f32) {
    if flipped { (to, from) } else { (from, to) }
}

const SHADER: &str = r#"
struct Place {
    origin: vec2<f32>,
    size: vec2<f32>,
    scale: f32,
    encoded: f32,
}
var<immediate> place: Place;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var filtering: sampler;

struct Quad {
    // The box's center and half its size, in points.
    @location(0) frame: vec4<f32>,
    // The source's UVs at the box's top-left and bottom-right corners.
    @location(1) uv: vec4<f32>,
    // The turn's cosine and sine, the opacity, and 1 for grayscale.
    @location(2) look: vec4<f32>,
}

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // The pixel's offset from the box's center along the box's own axes.
    @location(1) local: vec2<f32>,
    // Half the box's size in pixels.
    @location(2) @interpolate(flat) extent: vec2<f32>,
    @location(3) @interpolate(flat) bounds: vec4<f32>,
    @location(4) @interpolate(flat) look: vec2<f32>,
}

@vertex
fn vs(@builtin(vertex_index) index: u32, quad: Quad) -> Out {
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u)) * 2.0 - 1.0;
    let extent = max(quad.frame.zw * place.scale, vec2<f32>(0.0001));
    // Half a pixel past each edge, which the fragment shader fades across.
    let local = corner * (extent + 0.5);
    let turned = vec2<f32>(
        local.x * quad.look.x - local.y * quad.look.y,
        local.x * quad.look.y + local.y * quad.look.x,
    );
    let at = (place.origin + quad.frame.xy * place.scale + turned) / place.size * 2.0 - 1.0;
    var out: Out;
    out.position = vec4<f32>(at.x, -at.y, 0.0, 1.0);
    out.uv = mix(quad.uv.xy, quad.uv.zw, local / extent * 0.5 + 0.5);
    out.local = local;
    out.extent = extent;
    out.bounds = quad.uv;
    out.look = quad.look.zw;
    return out;
}

fn encode(c: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3<f32>(0.0031308));
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    // Samples stay half a texel inside the part of the source the box shows, so its edge never
    // blends with what a crop cut away beside it.
    let texel = 0.5 / vec2<f32>(textureDimensions(image));
    let low = min(in.bounds.xy, in.bounds.zw) + texel;
    let high = max(in.bounds.xy, in.bounds.zw) - texel;
    let uv = clamp(in.uv, min(low, high), max(low, high));
    // The texture gives linear light, premultiplied. Live crop previews sample a sub-rect of the
    // whole-image texture, so they read mip 0 to keep coarser mips from mixing outside pixels in.
    let flags = u32(in.look.y + 0.5);
    let sampled_mip = textureSampleGrad(image, filtering, uv, dpdx(in.uv), dpdy(in.uv));
    let sampled_base = textureSampleLevel(image, filtering, uv, 0.0);
    var color = select(sampled_mip, sampled_base, (flags & 2u) != 0u);
    if (flags & 1u) != 0u {
        color = vec4<f32>(vec3<f32>(dot(color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722))), color.a);
    }
    let inside = in.extent - abs(in.local) + 0.5;
    color *= in.look.x * clamp(min(inside.x, inside.y), 0.0, 1.0);
    if place.encoded > 0.5 && color.a > 0.0 {
        color = vec4<f32>(encode(color.rgb / color.a) * color.a, color.a);
    }
    return color;
}
"#;

/// Everything the pass keeps on one device.
struct Gpu {
    key: DeviceKey,
    layout: wgpu::BindGroupLayout,
    module: wgpu::ShaderModule,
    sampler: wgpu::Sampler,
    /// Pipelines by the format of the pass they draw into: a layer's differs from the window's.
    pipelines: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
    /// The frame's quads.
    instances: wgpu::Buffer,
    /// A texture for each source the pass has drawn.
    textures: HashMap<Source, Texture>,
}

/// A source's texels on the GPU with every mip level, bound with the sampler.
struct Texture {
    bound: wgpu::BindGroup,
    /// The part of the texture a quad shows, as UVs: all of it, but for a crop that ends inside
    /// a texel.
    shows: [f32; 4],
    /// The serial of the animation frame the texels are of. 0 for a still.
    frame: u64,
}

impl Gpu {
    fn new(device: &wgpu::Device, key: DeviceKey) -> Self {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("board image"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("board images"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("board images"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        Self {
            key,
            layout,
            module,
            sampler,
            pipelines: HashMap::new(),
            instances: instance_buffer(device, 64),
            textures: HashMap::new(),
        }
    }

    /// A texture of `source`'s texels with every mip level, or `None` if `image` has none to
    /// give. An animated image's are those of `playing`, the frame it shows.
    fn texture(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        source: &Source,
        image: &Image,
        playing: Option<&animation::Frame>,
    ) -> Option<Texture> {
        let whole = match playing {
            Some(frame) => Cow::Borrowed(&frame.level),
            None => {
                let (width, height, rgba) = image.to_rgba()?;
                Cow::Owned(Level::premultiplied(width, height, rgba))
            }
        };
        let (mut level, shows) = match source.crop() {
            Some(crop) => {
                let part = Part::of(crop, whole.width, whole.height);
                (Cow::Owned(whole.part(part.texels)), part.shows)
            }
            None => (whole, WHOLE),
        };
        let limit = device.limits().max_texture_dimension_2d;
        while level.width.max(level.height) > limit {
            level = Cow::Owned(level.halved());
        }
        let mips = level.width.max(level.height).ilog2() + 1;
        let extent = |level: &Level| wgpu::Extent3d {
            width: level.width,
            height: level.height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("board image"),
            size: extent(&level),
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for mip in 0..mips {
            if mip > 0 {
                level = Cow::Owned(level.halved());
            }
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: mip,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &level.texels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(level.width * 4),
                    rows_per_image: None,
                },
                extent(&level),
            );
        }
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bound = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("board image"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        Some(Texture {
            bound,
            shows,
            frame: playing.map_or(0, |frame| frame.serial),
        })
    }

    fn pipeline(
        &mut self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
    ) -> &wgpu::RenderPipeline {
        let Self {
            pipelines,
            layout,
            module,
            ..
        } = self;
        pipelines.entry(format).or_insert_with(|| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("board images"),
                bind_group_layouts: &[Some(layout)],
                immediate_size: size_of::<Place>() as u32,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("board images"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Quad>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x4,
                            1 => Float32x4,
                            2 => Float32x4,
                        ],
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    /// Draws the quads in `batch`, each with the texture `shown` names for it, at `site`.
    fn draw(
        &mut self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        site: &EffectSite<'_>,
        batch: Range<u32>,
        shown: &[Source],
    ) {
        let [x, y, ..] = site.instance.rect;
        let place = Place {
            origin: [x - site.origin[0], y - site.origin[1]],
            size: [site.size[0] as f32, site.size[1] as f32],
            scale: site.scale,
            encoded: f32::from(u8::from(site.srgb_blend)),
        };
        pass.set_pipeline(self.pipeline(device, site.format));
        pass.set_immediates(0, bytemuck::bytes_of(&place));
        pass.set_vertex_buffer(0, self.instances.slice(..));
        for index in batch {
            let Some(texture) = self.textures.get(&shown[index as usize]) else {
                continue;
            };
            pass.set_bind_group(0, &texture.bound, &[]);
            pass.draw(0..4, index..index + 1);
        }
    }
}

fn instance_buffer(device: &wgpu::Device, quads: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("board images"),
        size: (quads * size_of::<Quad>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// Draws the app's frames: Rune's own pass, with the board's images painted at their slots.
#[derive(Default)]
pub struct QuadCompositor {
    gpu: Option<Gpu>,
    /// Whether the last frame had images to draw.
    drew: bool,
}

impl QuadCompositor {
    /// How many textures the pass keeps on the GPU: one for each blob the board shows, and one
    /// more for each part of a blob that a crop keeps.
    pub fn textures(&self) -> usize {
        self.gpu.as_ref().map_or(0, |gpu| gpu.textures.len())
    }
}

impl Compositor<AppState> for QuadCompositor {
    fn features(&self) -> wgpu::Features {
        wgpu::Features::IMMEDIATES
    }

    fn render(&mut self, f: &mut Frame<'_, AppState>) {
        let state = &f.rt.state;
        let scene = state.scene();
        let cropping = match scene.interaction() {
            Interaction::Cropping { id, .. } => Some(*id),
            _ => None,
        };
        let source = |item: &CanvasItem| {
            let (blob, image) = decoded(state, item)?;
            Some((Source::of(blob, item, cropping == Some(item.id)), image))
        };
        if let Some(gpu) = &mut self.gpu {
            let drawn_from: HashSet<Source> = scene
                .items()
                .values()
                .filter_map(|item| Some(source(item)?.0))
                .collect();
            gpu.textures.retain(|source, _| drawn_from.contains(source));
        }
        // Only the board has images of its own to paint. A gallery or the viewer mounts no slot,
        // and a slot still leaving the tree as one of them comes in draws nothing.
        let on_board = matches!(state.view(), ViewMode::Canvas);
        let runs: Vec<(u32, Range<usize>)> =
            f.rt.effect_slots()
                .filter(|slot| on_board && slot.mark == SLOT)
                .map(|slot| {
                    let [start, len, ..] = slot.data;
                    (slot.index, start as usize..(start + len) as usize)
                })
                .collect();
        self.drew = !runs.is_empty();
        if runs.is_empty() {
            return f.draw_ui();
        }

        let (device, queue, key) = (f.device, f.queue, f.device_key());
        let gpu = match &mut self.gpu {
            Some(gpu) if gpu.key == key => gpu,
            stale => stale.insert(Gpu::new(device, key)),
        };
        let visible = scene.visible_items(CULL_MARGIN_PX);
        let mut quads = Vec::new();
        // What each quad samples.
        let mut shown = Vec::new();
        // The quads each slot draws, by the slot's place in the frame.
        let mut batches = Vec::new();
        for (slot, run) in runs {
            let first = quads.len() as u32;
            for item in visible.get(run).into_iter().flatten() {
                let Some((source, image)) = source(item) else {
                    continue;
                };
                let playing = state.frame(&source.blob);
                let frame = playing.map_or(0, |frame| frame.serial);
                let drawn = gpu.textures.get(&source);
                if drawn.is_none_or(|texture| texture.frame != frame) {
                    let Some(texture) = gpu.texture(device, queue, &source, image, playing) else {
                        continue;
                    };
                    gpu.textures.insert(source, texture);
                }
                // A cropped source's texture is the crop alone. Any other is the whole picture,
                // of which the box shows its crop.
                let shows = match (source.crop, &item.kind) {
                    (Some(_), _) => gpu.textures[&source].shows,
                    (
                        None,
                        CanvasItemKind::Image {
                            crop: Some(crop), ..
                        },
                    ) => [crop.x, crop.y, crop.x + crop.w, crop.y + crop.h],
                    (None, _) => WHOLE,
                };
                let cropping = cropping == Some(item.id);
                push_quads(&mut quads, item, scene.camera(), cropping, shows);
                shown.resize(quads.len(), source);
            }
            batches.push((slot, first..quads.len() as u32));
        }
        let bytes: &[u8] = bytemuck::cast_slice(&quads);
        if bytes.len() as u64 > gpu.instances.size() {
            gpu.instances = instance_buffer(device, quads.len().next_power_of_two());
        }
        if !bytes.is_empty() {
            f.write_buffer(&gpu.instances, 0, bytes);
        }

        let clear = f.rt.clear_color();
        f.ui.set_fade_stops(f.rt.fade_stops());
        f.ui.prepare(device, queue, &mut f.rt.text.atlas, &f.rt.instances, f.size);
        f.ui.draw_with(f.encoder, f.target, clear, &mut |pass, site| {
            if let Some((_, batch)) = batches.iter().find(|(slot, _)| *slot == site.index) {
                gpu.draw(device, pass, site, batch.clone(), &shown);
            }
        });
    }

    fn release_gpu(&mut self) {
        self.gpu = None;
    }

    fn draws_own(&self) -> bool {
        self.drew
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::WindowMode;
    use image::{ImageFormat, Rgb, RgbImage};
    use refhaven_core::{CanvasOp, Command, CommandOutcome, Library, NormalizedRect};
    use refhaven_scene::{
        Command as SceneCommand, ItemId, MIN_ZOOM, Radians, SceneInput, WorldPt, world_to_screen,
    };
    use rune::compose::Frame;
    use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
    use rune::{Cx, Env, Runtime, el};
    use std::io::Cursor;
    use std::sync::Arc;
    use tempfile::TempDir;

    const PURE_RED: [u8; 3] = [255, 0, 0];
    const PURE_BLUE: [u8; 3] = [0, 0, 255];

    fn images_only(s: &AppState, _cx: &mut Cx<AppState>) -> El {
        let visible = s.scene().visible_items(CULL_MARGIN_PX);
        let mut root = el().w_full().h_full();
        for (index, layer) in layers(s, &visible).into_iter().enumerate() {
            if let Layer::Images(run) = layer {
                root = root.child(slot(index, run));
            }
        }
        root
    }

    #[test]
    fn a_live_crop_preview_shrunk_to_a_few_pixels_shows_nothing_of_what_it_cut_away() {
        let dir = TempDir::new().expect("temp dir");
        let mut library = Library::open(dir.path()).expect("open library");
        let inbox = library.ensure_default_collection().expect("inbox").id;
        let halves = RgbImage::from_fn(512, 256, |x, _| {
            Rgb(if x < 256 { PURE_RED } else { PURE_BLUE })
        });
        let mut bytes = Cursor::new(Vec::new());
        halves
            .write_to(&mut bytes, ImageFormat::Png)
            .expect("encode test image");
        let ref_id = match library
            .apply(Command::SaveImage {
                bytes: bytes.into_inner(),
                name: "halves.png".to_owned(),
                note: None,
                source_url: None,
                collection_id: Some(inbox),
            })
            .expect("save image")
        {
            CommandOutcome::ImageSaved { record, .. } => record.id,
            other => panic!("expected Ref, got {other:?}"),
        };
        let whole = library
            .load_canvas(inbox)
            .expect("load canvas")
            .items
            .remove(0);

        let scale = 2.0f32;
        let viewport = (640.0f32, 480.0f32);
        let size = ((viewport.0 * scale) as u32, (viewport.1 * scale) as u32);
        let camera = Camera {
            origin: WorldPt::new(0.0, 0.0),
            zoom: MIN_ZOOM,
        };
        let pixel = 1.0 / (MIN_ZOOM * f64::from(scale));
        let red_half = NormalizedRect::new(0.0, 0.0, 0.5, 1.0).expect("crop");

        let mut compositor = QuadCompositor::default();
        let gpu = Gpu::try_with_features(Gpu::instance(), None, compositor.features())
            .expect("a GPU to draw on");
        let mut renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
        let target = Offscreen::new(&gpu.device, size.0, size.1);

        for wide in [1u32, 2, 3, 5, 7] {
            let side = f64::from(wide) * pixel;
            let item = CanvasItem {
                id: ItemId::new(),
                parent: None,
                center: WorldPt::new(200.0 * pixel + side / 2.0, 200.0 * pixel + side / 2.0),
                width: side,
                height: side,
                rotation: Radians(0.0),
                z: whole.z.clone(),
                kind: CanvasItemKind::Image {
                    ref_id,
                    crop: Some(red_half),
                    flip_x: false,
                    flip_y: false,
                    grayscale: false,
                    opacity: 1.0,
                },
            };
            library
                .apply(Command::ApplyCanvas {
                    collection_id: inbox,
                    ops: library
                        .load_canvas(inbox)
                        .expect("load canvas")
                        .items
                        .into_iter()
                        .map(|old| CanvasOp::Remove(old.id))
                        .chain(std::iter::once(CanvasOp::Upsert(item.clone())))
                        .collect(),
                })
                .expect("place single cropped item");
            library
                .apply(Command::SaveCamera {
                    collection_id: inbox,
                    camera,
                })
                .expect("save camera");

            let opened = Library::open(dir.path()).expect("reopen library");
            let mut state = AppState::open(opened, WindowMode::normal()).expect("open app");
            state.connect_images(Arc::new(|| {}));
            for image in state.decoded_images() {
                let _ = image.wait();
            }
            state.dispatch(SceneInput::Command(SceneCommand::SelectAll));
            state.dispatch(SceneInput::Command(SceneCommand::EnterCrop));
            assert!(matches!(
                state.scene().interaction(),
                Interaction::Cropping { id, .. } if *id == item.id
            ));

            let mut rt = Runtime::new(state, images_only, viewport, Env::new(true, scale));
            rt.frame(1.0 / 60.0);
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            compositor.render(&mut Frame {
                device: &gpu.device,
                queue: &gpu.queue,
                encoder: &mut encoder,
                target: &target.view,
                format: OFFSCREEN_FORMAT,
                size,
                dt: 1.0 / 60.0,
                update_ms: 0.0,
                rt: &mut rt,
                ui: &mut renderer,
            });
            target.copy(&mut encoder);
            renderer.submit(&gpu.queue, encoder);
            let rgba = target.read(&gpu.device);

            let top_left = world_to_screen(
                camera,
                WorldPt::new(
                    item.center.x - item.width / 2.0,
                    item.center.y - item.height / 2.0,
                ),
            );
            for (x, y) in (0..wide).flat_map(|x| (0..wide).map(move |y| (x, y))) {
                let px = (top_left.x * scale + x as f32 + 0.5).floor() as u32;
                let py = (top_left.y * scale + y as f32 + 0.5).floor() as u32;
                let offset = ((py * size.0 + px) * 4) as usize;
                let rgb = [rgba[offset], rgba[offset + 1], rgba[offset + 2]];
                assert_eq!(
                    rgb, PURE_RED,
                    "live crop preview pixel ({x}, {y}) at {wide} px wide must stay pure red"
                );
            }
            assert_eq!(
                compositor.textures(),
                1,
                "live crop preview reuses the whole-image texture without allocating crop textures"
            );
        }
    }
}
