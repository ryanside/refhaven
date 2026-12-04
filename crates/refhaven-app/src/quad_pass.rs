//! Board images drawn by the GPU: each decoded image is one textured quad in a `wgpu` pass of the
//! app's own, recorded inside Rune's pass at an effect slot. A quad carries its turn, flips, crop,
//! opacity and grayscale, so no image needs an offscreen layer.
//!
//! The view and the pass agree through the canvas's visible items in paint order. The view splits
//! them into `Layer`s and mounts one effect slot per run of images, whose payload is the run's
//! range of those items. The pass draws the images in that range, so a note between two images
//! still paints between them.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::LazyLock;

use bytemuck::{Pod, Zeroable};
use refhaven_scene::{
    BlobHash, Camera, CanvasItem, CanvasItemKind, Interaction, NormalizedRect, Obb,
    uncropped_world_box, world_to_screen,
};
use rune::color::{srgb_decode, srgb_encode};
use rune::compose::{Compositor, DeviceKey, Frame};
use rune::render::EffectSite;
use rune::{Anim, El, Image, wgpu};

use crate::app::{AppState, ViewMode};

/// How far past the window's edges items still mount, so a pan doesn't reveal empty space.
pub(crate) const CULL_MARGIN_PX: f32 = 96.0;
/// The mark of the effect slots the pass draws into.
const SLOT: u32 = 1;
/// How much of its opacity the whole image keeps behind the part a crop shows, while cropping.
const GHOST_OPACITY: f32 = 0.3;
/// How many steps of linear light `ENCODE` holds.
const ENCODE_STEPS: usize = 4096;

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
    /// 1 to draw in grayscale, 0 in color.
    grayscale: f32,
}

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
fn push_quads(quads: &mut Vec<Quad>, item: &CanvasItem, camera: Camera, cropping: bool) {
    let CanvasItemKind::Image {
        crop,
        flip_x,
        flip_y,
        grayscale,
        opacity,
        ..
    } = item.kind
    else {
        return;
    };
    let quad = |frame: Obb, shown: NormalizedRect, opacity: f32| {
        let center = world_to_screen(camera, frame.center);
        let (sin, cos) = frame.rotation.0.sin_cos();
        let (u, v) = (
            span(shown.x, shown.w, flip_x),
            span(shown.y, shown.h, flip_y),
        );
        Quad {
            center: [center.x, center.y],
            half: [
                (frame.width * camera.zoom / 2.0) as f32,
                (frame.height * camera.zoom / 2.0) as f32,
            ],
            uv: [u.0, v.0, u.1, v.1],
            turn: [cos as f32, sin as f32],
            opacity,
            grayscale: f32::from(u8::from(grayscale)),
        }
    };
    if cropping && let Some(whole) = uncropped_world_box(item) {
        quads.push(quad(whole, NormalizedRect::FULL, opacity * GHOST_OPACITY));
    }
    quads.push(quad(
        item.obb(),
        crop.unwrap_or(NormalizedRect::FULL),
        opacity,
    ));
}

/// Where a span of the source starts and ends across its box: backwards when flipped.
fn span(start: f32, len: f32, flipped: bool) -> (f32, f32) {
    if flipped {
        (start + len, start)
    } else {
        (start, start + len)
    }
}

/// sRGB bytes as linear light.
static DECODE: LazyLock<[f32; 256]> =
    LazyLock::new(|| std::array::from_fn(|byte| srgb_decode(byte as f32 / 255.0)));
/// Linear light in `ENCODE_STEPS` steps as sRGB bytes. Fine enough that every byte `DECODE` takes
/// comes back as itself, so a flat color keeps its exact value down the mip chain.
static ENCODE: LazyLock<Vec<u8>> = LazyLock::new(|| {
    (0..=ENCODE_STEPS)
        .map(|step| (srgb_encode(step as f32 / ENCODE_STEPS as f32) * 255.0).round() as u8)
        .collect()
});

/// One mip level: RGBA texels premultiplied in linear light and then sRGB-encoded, which is what
/// an `Rgba8UnormSrgb` texture filters correctly.
struct Level {
    width: u32,
    height: u32,
    texels: Vec<u8>,
}

impl Level {
    /// The first level, from straight-alpha sRGB texels.
    fn premultiplied(width: u32, height: u32, mut texels: Vec<u8>) -> Self {
        let (decode, encode) = (&*DECODE, &*ENCODE);
        for [red, green, blue, alpha] in texels.as_chunks_mut::<4>().0 {
            if *alpha == u8::MAX {
                continue;
            }
            let coverage = f32::from(*alpha) / 255.0;
            for channel in [red, green, blue] {
                *channel = encoded(encode, decode[usize::from(*channel)] * coverage);
            }
        }
        Self {
            width,
            height,
            texels,
        }
    }

    /// The next level down: each texel the average, in linear light, of the two by two above it.
    /// An odd last column or row is left out, as the GPU's own level sizes round down.
    fn halved(&self) -> Self {
        let (decode, encode) = (&*DECODE, &*ENCODE);
        let (width, height) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let last = self.width as usize - 1;
        let mut texels = Vec::with_capacity(width as usize * height as usize * 4);
        for y in 0..height {
            let (top, bottom) = (self.row(2 * y), self.row(2 * y + 1));
            for x in 0..width as usize {
                let (left, right) = (2 * x * 4, (2 * x + 1).min(last) * 4);
                let four = [
                    &top[left..left + 4],
                    &top[right..right + 4],
                    &bottom[left..left + 4],
                    &bottom[right..right + 4],
                ];
                for channel in 0..3 {
                    let light: f32 = four
                        .iter()
                        .map(|texel| decode[usize::from(texel[channel])])
                        .sum();
                    texels.push(encoded(encode, light / 4.0));
                }
                let alpha: u32 = four.iter().map(|texel| u32::from(texel[3])).sum();
                texels.push(((alpha + 2) / 4) as u8);
            }
        }
        Self {
            width,
            height,
            texels,
        }
    }

    /// Row `y`'s texels, or the last row's when `y` is past it.
    fn row(&self, y: u32) -> &[u8] {
        let len = self.width as usize * 4;
        let start = y.min(self.height - 1) as usize * len;
        &self.texels[start..start + len]
    }
}

/// Linear light, from 0 to 1, as an sRGB byte.
fn encoded(encode: &[u8], light: f32) -> u8 {
    encode[(light * ENCODE_STEPS as f32 + 0.5) as usize]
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
    // The texture gives linear light, premultiplied.
    var color = textureSampleGrad(image, filtering, uv, dpdx(in.uv), dpdy(in.uv));
    if in.look.y > 0.5 {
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
    /// A mipmapped texture, bound with the sampler, for each blob the pass has drawn.
    textures: HashMap<BlobHash, wgpu::BindGroup>,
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

    /// A texture of `image`'s pixels with every mip level, or `None` if it has none to give.
    fn texture(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image: &Image,
    ) -> Option<wgpu::BindGroup> {
        let (width, height, rgba) = image.to_rgba()?;
        let mut level = Level::premultiplied(width, height, rgba);
        let limit = device.limits().max_texture_dimension_2d;
        while level.width.max(level.height) > limit {
            level = level.halved();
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
                level = level.halved();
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
        Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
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
        }))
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
        shown: &[BlobHash],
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
            pass.set_bind_group(0, texture, &[]);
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
    /// How many blobs have a texture on the GPU.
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
        if let Some(gpu) = &mut self.gpu {
            gpu.textures.retain(|hash, _| state.shows(hash));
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
        let scene = state.scene();
        let visible = scene.visible_items(CULL_MARGIN_PX);
        let cropping = match scene.interaction() {
            Interaction::Cropping { id, .. } => Some(*id),
            _ => None,
        };
        let mut quads = Vec::new();
        // The blob each quad shows.
        let mut shown = Vec::new();
        // The quads each slot draws, by the slot's place in the frame.
        let mut batches = Vec::new();
        for (slot, run) in runs {
            let first = quads.len() as u32;
            for item in visible.get(run).into_iter().flatten() {
                let Some((hash, image)) = decoded(state, item) else {
                    continue;
                };
                if !gpu.textures.contains_key(&hash) {
                    let Some(texture) = gpu.texture(device, queue, image) else {
                        continue;
                    };
                    gpu.textures.insert(hash, texture);
                }
                push_quads(&mut quads, item, scene.camera(), cropping == Some(item.id));
                shown.resize(quads.len(), hash);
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

    #[test]
    fn every_srgb_byte_survives_the_trip_through_linear_light() {
        for byte in 0..=u8::MAX {
            assert_eq!(encoded(&ENCODE, DECODE[usize::from(byte)]), byte);
        }
    }

    #[test]
    fn halving_averages_two_by_two_and_keeps_a_flat_color() {
        let flat = Level::premultiplied(5, 3, [40, 120, 200, 255].repeat(15));
        let half = flat.halved();
        assert_eq!((half.width, half.height), (2, 1));
        assert_eq!(half.texels, [40, 120, 200, 255].repeat(2));

        // Black beside white averages to half the light, which is brighter than half the bytes.
        let checker = Level::premultiplied(2, 1, vec![0, 0, 0, 255, 255, 255, 255, 255]);
        assert_eq!(checker.halved().texels, [188, 188, 188, 255]);
    }

    #[test]
    fn a_translucent_texel_is_premultiplied_in_linear_light() {
        let level = Level::premultiplied(2, 1, vec![255, 255, 255, 128, 200, 100, 50, 0]);
        assert_eq!(level.texels, [188, 188, 188, 128, 0, 0, 0, 0]);
    }
}
