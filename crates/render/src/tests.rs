//! Off-screen rendering: needs a GPU adapter (Metal on macOS); skipped when there is none.

use glam::{DMat4, DVec2, DVec3, Mat4};
use skraft_kernel::Solid;

use super::*;

fn device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).ok()?;
    let required_features = adapter.features() & OPTIONAL_FEATURES;
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_features, ..Default::default() })).ok()
}

/// Renders `frame` and reads the target back as RGBA8 rows.
fn draw(r: &mut Renderer, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2], frame: &Frame<'_>) -> Vec<u8> {
    let mut enc = device.create_command_encoder(&Default::default());
    r.render(device, queue, &mut enc, size, frame);
    queue.submit([enc.finish()]);
    Readback::wait(device, queue, r.target_texture().unwrap()).unwrap().1
}

fn pixel(px: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * w + x) * 4) as usize;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

fn save(px: &[u8], size: [u32; 2], name: &str) {
    let Ok(dir) = std::env::var("SKRAFT_SNAPSHOTS") else { return };
    let f = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), size[0], size[1]);
    e.set_color(png::ColorType::Rgba);
    e.write_header().unwrap().write_image_data(px).unwrap();
}

/// Three placements of one definition (a cube with a cylinder on top), seen from a camera, all
/// shifted by `offset` (the camera too): the picture must not depend on it.
fn scene(r: &mut Renderer, device: &wgpu::Device, queue: &wgpu::Queue, offset: DVec3, highlight: bool, decor: bool) -> Vec<u8> {
    let cube = Solid::new_box(offset, DVec3::splat(10.0)).unwrap().mesh().unwrap();
    let cyl = Solid::new_cylinder(offset + DVec3::new(5.0, 5.0, 10.0), 3.0, 8.0).unwrap().mesh().unwrap();
    // The revision changes with the offset: the definition's mesh is re-uploaded.
    r.set_mesh(device, 7, offset.x.to_bits(), &[Part { id: 1, mesh: &cube, face_paint: &[] }, Part { id: 2, mesh: &cyl, face_paint: &[] }]);
    let at = |i: i32| DMat4::from_translation(DVec3::new(i as f64 * 20.0 - 25.0, 0.0, 0.0));
    let placements = (0..3).map(|i| Placement::new(at(i))).collect();
    let batches = [Batch::new(7, placements)];
    let size = SIZE;
    let eye = offset + DVec3::new(-20.0, -70.0, 50.0);
    let view = glam::dcamera::rh::view::look_at_mat4(eye, offset + DVec3::new(0.0, 5.0, 5.0), DVec3::Z);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, size[0] as f32 / size[1] as f32, 1.0);
    let hl = [Highlight {
        key: 7,
        part: 1,
        transform: at(1),
        face_tint: [0.1, 0.3, 0.9, 0.5],
        edge_tint: [0.1, 0.3, 0.9, 1.0],
        material: NO_MATERIAL,
        ghost: false,
        face: None,
        texture: None,
    }];
    let frame = Frame {
        view,
        proj,
        batches: &batches,
        highlights: if highlight { &hl } else { &[] },
        grid: decor.then_some(Grid { centre: DVec2::ZERO, radius: 100.0, levels: [1.0, 10.0, 100.0, 1e3, 1e4], fade: 4.0 }),
        axes: decor,
        ..flat_frame(&[], &[], &[], &[])
    };
    draw(r, device, queue, size, &frame)
}

const SIZE: [u32; 2] = [320, 200];

#[test]
fn draws_instanced_definition_and_highlight() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let plain = scene(&mut r, &device, &queue, DVec3::ZERO, false, true);
    save(&plain, SIZE, "plain");
    // The middle cube covers the centre of the picture.
    let c = pixel(&plain, SIZE[0], 160, 115);
    assert_ne!(c, [255, 255, 255, 255], "centre is background");

    // Highlight the middle placement's cube: the centre turns blue.
    let lit = scene(&mut r, &device, &queue, DVec3::ZERO, true, true);
    save(&lit, SIZE, "highlight");
    let h = pixel(&lit, SIZE[0], 160, 115);
    assert!(h[2] > h[0] + 30, "highlighted pixel {h:?} is not blue (was {c:?})");
}

/// The light quality (docs/render/display.md#light-mode) draws the same scene, at one sample a
/// pixel: its target takes 8 bytes a pixel, not 36.
#[test]
fn the_light_quality_draws_with_less_memory() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut full = Renderer::new(&device);
    let mut light = Renderer::with_quality(&device, Quality::Light);
    let (a, b) =
        (scene(&mut full, &device, &queue, DVec3::ZERO, false, true), scene(&mut light, &device, &queue, DVec3::ZERO, false, true));
    save(&b, SIZE, "light");
    assert_ne!(pixel(&b, SIZE[0], 160, 115), [255, 255, 255, 255], "centre is background");
    assert_eq!(pixel(&a, SIZE[0], 160, 115), pixel(&b, SIZE[0], 160, 115), "the same colour inside a face");
    let pixels = u64::from(SIZE[0] * SIZE[1]);
    assert_eq!((full.gpu_memory().target, light.gpu_memory().target), (36 * pixels, 8 * pixels));
    // A texture: its largest level left out, a quarter of the memory (the last texel's apart).
    let levels = texture_levels(vec![128; (TEXTURE_SIZE * TEXTURE_SIZE * 4) as usize]);
    full.set_textures(&device, &queue, &[(1, &levels)]);
    light.set_textures(&device, &queue, &[(1, &levels)]);
    assert_eq!(full.gpu_memory().textures - 4 * light.gpu_memory().textures, 4);
}

#[test]
fn far_from_the_origin_looks_the_same() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let near = scene(&mut r, &device, &queue, DVec3::ZERO, true, false);
    // 100 km away: a naive f32 world transform has a 8 mm step there.
    let far = scene(&mut r, &device, &queue, DVec3::new(1e8, -3e7, 0.0), true, false);
    save(&far, SIZE, "far");
    // The same picture (no grid or axes: those stay at the world origin).
    let differing = near.chunks(4).zip(far.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 8)).count();
    assert!(differing < 40, "{differing} pixels differ 100 km away");
}

/// Wide edges keep their full width where neighbouring faces rise towards the eye: the
/// concave corners of a pocket, seen from above at an angle.
#[test]
fn concave_edges_are_not_buried() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    use skraft_kernel::BooleanOp;
    let block = Solid::new_box(DVec3::ZERO, DVec3::new(40.0, 40.0, 20.0)).unwrap();
    let pocket = Solid::new_box(DVec3::new(10.0, 10.0, 5.0), DVec3::new(20.0, 20.0, 20.0)).unwrap();
    let mesh = block.boolean(&pocket, BooleanOp::Difference).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 0, &[Part { id: 1, mesh: &mesh, face_paint: &[] }]);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])];
    let size = [640, 400];
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(-30.0, -60.0, 90.0), DVec3::new(20.0, 20.0, 5.0), DVec3::Z);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.6, size[0] as f32 / size[1] as f32, 1.0);
    let frame = Frame { view, proj, batches: &batches, pixels_per_point: 2.0, ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "pocket");
    // Along the pocket's far vertical corner (x = 30, y = 30, z from 5 to 20), the ink is
    // there: a dark pixel within a pixel of the projected line.
    let to_px = |p: DVec3| {
        let c = proj.as_dmat4() * view * p.extend(1.0);
        let n = c.truncate() / c.w;
        ((n.x + 1.0) * 0.5 * size[0] as f64, (1.0 - n.y) * 0.5 * size[1] as f64)
    };
    let mut buried = 0;
    for k in 1..10 {
        let (x, y) = to_px(DVec3::new(30.0, 30.0, 5.0 + 15.0 * k as f64 / 10.0));
        let dark = (-1..=1).any(|d| {
            let p = pixel(&px, size[0], (x.round() as i32 + d) as u32, y.round() as u32);
            p[0] < 80
        });
        if !dark {
            buried += 1;
        }
    }
    assert_eq!(buried, 0, "{buried} of 9 samples of the concave edge are not drawn");
}

#[test]
fn a_mirrored_placement_shows_its_outside() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    // A cube centred on the origin: mirrored about X it covers the same pixels, its triangles
    // wound the other way. Its faces must stay front faces (not the blue-grey of back faces).
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 3, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(-20.0, -30.0, 25.0), DVec3::ZERO, DVec3::Z);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let mut shot = |transform: DMat4| {
        let batches = [Batch::new(3, vec![Placement::new(transform)])];
        let frame = Frame { view, proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
        draw(&mut r, &device, &queue, SIZE, &frame)
    };
    let plain = shot(DMat4::IDENTITY);
    let mirrored = shot(DMat4::from_scale(DVec3::new(-1.0, 1.0, 1.0)));
    save(&mirrored, SIZE, "mirrored");
    let (a, b) = (pixel(&plain, SIZE[0], 160, 100), pixel(&mirrored, SIZE[0], 160, 100));
    assert_ne!(a, [255, 255, 255, 255], "the cube covers the centre");
    let diff = a.iter().zip(&b).map(|(x, y)| x.abs_diff(*y)).max().unwrap();
    assert!(diff <= 2, "mirrored {b:?} vs plain {a:?}");
}

fn shot(
    r: &mut Renderer,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    view: DMat4,
    placement: Placement,
    style: Style<'_>,
) -> (Vec<u8>, bool) {
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let batches = [Batch::new(1, vec![placement])];
    let frame = Frame { view, proj, style, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
    let mut enc = device.create_command_encoder(&Default::default());
    let drew = r.render(device, queue, &mut enc, SIZE, &frame);
    queue.submit([enc.finish()]);
    (draw(r, device, queue, SIZE, &frame), drew)
}

fn front_view() -> DMat4 {
    glam::dcamera::rh::view::look_at_mat4(DVec3::new(-20.0, -30.0, 25.0), DVec3::ZERO, DVec3::Z)
}

#[test]
fn a_still_frame_is_not_drawn_again() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let p = Placement::new(DMat4::IDENTITY);
    let (first, drew) = shot(&mut r, &device, &queue, front_view(), p, Style::default());
    assert!(drew, "the first frame is drawn");
    // `shot` renders the same frame twice: the second time, nothing is drawn.
    let mut enc = device.create_command_encoder(&Default::default());
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let batches = [Batch::new(1, vec![p])];
    let frame = Frame { view: front_view(), proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
    assert!(!r.render(&device, &queue, &mut enc, SIZE, &frame), "the same frame again");
    // The target still holds the picture.
    let again = draw(&mut r, &device, &queue, SIZE, &frame);
    assert_eq!(first, again);
    // Anything that changes the picture draws it: the camera, a colour, a new mesh.
    let moved = glam::dcamera::rh::view::look_at_mat4(DVec3::new(-21.0, -30.0, 25.0), DVec3::ZERO, DVec3::Z);
    assert!(shot(&mut r, &device, &queue, moved, p, Style::default()).1);
    let red = [[0.8, 0.05, 0.05, 1.0]];
    let style = Style { palette: &red, ..Style::default() };
    assert!(shot(&mut r, &device, &queue, moved, p, style).1, "a palette change");
    r.set_mesh(&device, 1, 2, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    assert!(shot(&mut r, &device, &queue, moved, p, style).1, "a new mesh");
}

#[test]
fn faces_take_their_colour_from_the_palette() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    let palette = [[0.8, 0.05, 0.05, 1.0], [0.05, 0.05, 0.8, 1.0]];
    let style = Style { palette: &palette, ..Style::default() };
    let at_centre = |px: &[u8]| pixel(px, SIZE[0], 160, 100);

    // The placement's colour: red.
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
    let (px, _) = shot(&mut r, &device, &queue, front_view(), p, style);
    save(&px, SIZE, "palette_placement");
    let c = at_centre(&px);
    assert!(c[0] > c[1] + 60 && c[0] > c[2] + 60, "{c:?} is not red");

    // Every face painted blue wins over the placement's red.
    let faces: Vec<u32> = vec![1; 6];
    r.set_mesh(&device, 1, 2, &[Part { id: 1, mesh: &cube, face_paint: &faces }]);
    let (px, _) = shot(&mut r, &device, &queue, front_view(), p, style);
    save(&px, SIZE, "palette_faces");
    let c = at_centre(&px);
    assert!(c[2] > c[0] + 60 && c[2] > c[1] + 60, "{c:?} is not blue");

    // No colour anywhere: the default front.
    r.set_mesh(&device, 1, 3, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let (px, _) = shot(&mut r, &device, &queue, front_view(), Placement::new(DMat4::IDENTITY), Style::default());
    let c = at_centre(&px);
    assert!(c[0].abs_diff(c[2]) < 60, "{c:?} is not the warm white");
}

/// One face of the cube highlighted alone, in a colour forced over its own paint (the face the
/// paint tool would paint): only that face changes.
#[test]
fn a_face_highlight_forces_its_colour_on_that_face_only() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    let palette = [[0.8, 0.05, 0.05, 1.0], [0.05, 0.05, 0.8, 1.0]];
    let style = Style { palette: &palette, ..Style::default() };
    // Every face painted red.
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[0; 6] }]);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])];
    let mut shoot = |material: u32, face: Option<u32>| {
        let hl = Highlight {
            key: 1,
            part: 1,
            transform: DMat4::IDENTITY,
            face_tint: NO_TINT,
            edge_tint: NO_TINT,
            material,
            ghost: false,
            face,
            texture: None,
        };
        let highlights = [hl];
        let frame = Frame { view: front_view(), proj, style, batches: &batches, highlights: &highlights, ..flat_frame(&[], &[], &[], &[]) };
        let mut enc = device.create_command_encoder(&Default::default());
        r.render(&device, &queue, &mut enc, SIZE, &frame);
        queue.submit([enc.finish()]);
        draw(&mut r, &device, &queue, SIZE, &frame)
    };
    let over = |a: u8, b: u8| a as i32 > b as i32 + 60;
    let red = |c: [u8; 4]| over(c[0], c[1]) && over(c[0], c[2]);
    let blue = |c: [u8; 4]| over(c[2], c[0]) && over(c[2], c[1]);
    // The whole part highlighted in blue: its faces' own red wins.
    let px = shoot(1, None);
    assert!(red(pixel(&px, SIZE[0], 160, 100)), "a part's highlight keeps its faces' paint");
    // Each face alone in blue: the one under the centre turns blue, the others leave it red.
    let mut turned = Vec::new();
    for face in 0..6 {
        let px = shoot(1, Some(face));
        let c = pixel(&px, SIZE[0], 160, 100);
        if blue(c) {
            turned.push(face);
            save(&px, SIZE, "face_forced");
        } else {
            assert!(red(c), "face {face}: {c:?}");
        }
    }
    assert_eq!(turned.len(), 1, "one face under the centre: {turned:?}");
    // That face forced to no material: the default colour, not its red.
    let c = pixel(&shoot(NO_MATERIAL, Some(turned[0])), SIZE[0], 160, 100);
    assert!(!red(c) && c[0].abs_diff(c[2]) < 60, "{c:?} is not the warm white");
}

#[test]
fn a_cylinder_shows_its_outline() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // A tall cylinder seen from the side: its B-rep edges are the two circles; its sides
    // are only silhouettes.
    let cyl = Solid::new_cylinder(DVec3::new(0.0, 0.0, -15.0), 6.0, 30.0).unwrap().mesh().unwrap();
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(0.0, -60.0, 0.0), DVec3::ZERO, DVec3::Z);
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cyl, face_paint: &[] }]);
    let p = Placement::new(DMat4::IDENTITY);
    let (with, _) = shot(&mut r, &device, &queue, view, p, Style::default());
    let (without, _) = shot(&mut r, &device, &queue, view, p, Style { silhouettes: false, ..Style::default() });
    save(&with, SIZE, "silhouette");
    // Along the middle row, the darkest pixel near each side.
    let dark = |px: &[u8]| (0..SIZE[0]).filter(|&x| pixel(px, SIZE[0], x, 100)[0] < 60).count();
    assert!(dark(&with) >= 2, "no outline drawn on the sides");
    assert_eq!(dark(&without), 0, "dark pixels without silhouettes");
}

#[test]
fn a_section_cuts_and_caps() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // A cube cut by the plane x = 0, the +x half removed; seen from +x, the cap faces the eye.
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(30.0, -10.0, 8.0), DVec3::ZERO, DVec3::Z);
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let palette = [[0.05, 0.6, 0.05, 1.0]];
    let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
    let section = Some(Section { origin: DVec3::ZERO, normal: DVec3::X });
    let style = Style { palette: &palette, section, cap_shade: 0.0, ..Style::default() };
    let (plain, _) = shot(&mut r, &device, &queue, view, p, Style { section: None, ..style });
    let (cut, _) = shot(&mut r, &device, &queue, view, p, style);
    save(&cut, SIZE, "section");
    let c = pixel(&cut, SIZE[0], 160, 100);
    // The centre shows the cap: flat, the part's green at full strength (no shading).
    assert!(c[1] > c[0] + 60 && c[1] > c[2] + 60, "cap {c:?} is not green");
    // The cut part is smaller on screen: fewer non-background pixels.
    let covered = |px: &[u8]| px.chunks(4).filter(|p| p[..3] != [255, 255, 255]).count();
    assert!(covered(&cut) < covered(&plain), "nothing was cut away");

    // The cap is hatched: along a row and a column across it, darker lines on the green, a few
    // points apart (whatever their direction); without hatches, flat.
    let row = |px: &[u8]| (140..180).map(|x| pixel(px, SIZE[0], x, 100)[1] as i32).collect::<Vec<_>>();
    let column = |px: &[u8]| (80..120).map(|y| pixel(px, SIZE[0], 160, y)[1] as i32).collect::<Vec<_>>();
    let spread = |r: Vec<i32>| r.iter().max().unwrap() - r.iter().min().unwrap();
    let lines = |r: &[i32]| r.windows(2).filter(|w| w[1] < w[0] - 20).count();
    let (hatched, down) = (row(&cut), column(&cut));
    let crossed = lines(&hatched) + lines(&down);
    assert!((3..=12).contains(&crossed), "{crossed} hatches across 40 px both ways: {hatched:?} {down:?}");
    let (flat, _) = shot(&mut r, &device, &queue, view, p, Style { hatch_opacity: 0.0, ..style });
    assert!(spread(row(&flat)) <= 2 && spread(column(&flat)) <= 2, "{:?} {:?}", row(&flat), column(&flat));
}

#[test]
fn a_cap_wins_over_a_part_lying_on_it() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // A green block standing on a red one (in contact at z = 0), cut at z = 5: looking down
    // through the cut, the green block's cap, not the red block's top under it — nor when the
    // red top rises a little into the green block (two curved meshes crossing by their chords).
    let green = Solid::new_box(DVec3::new(-5.0, -5.0, 0.0), DVec3::new(10.0, 10.0, 10.0)).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &green, face_paint: &[] }]);
    let palette = [[0.05, 0.6, 0.05, 1.0], [0.7, 0.05, 0.05, 1.0]];
    let placed = |material: u32| vec![Placement { material, ..Placement::new(DMat4::IDENTITY) }];
    // The red block drawn last: ties of the depth test go its way.
    let batches = [Batch::new(1, placed(0)), Batch::new(2, placed(1))];
    let section = Some(Section { origin: DVec3::new(0.0, 0.0, 5.0), normal: DVec3::Z });
    let style = Style { palette: &palette, section, hatch_opacity: 0.0, ..Style::default() };
    let cases = [(0.0, DVec3::new(3.0, -8.0, 40.0), "section_contact"), (0.0, DVec3::new(30.0, -45.0, 25.0), "section_contact_side")];
    for (rise, eye, name) in cases.into_iter().chain([(0.05, DVec3::new(3.0, -8.0, 40.0), "section_overlap")]) {
        let red = Solid::new_box(DVec3::new(-10.0, -10.0, -10.0), DVec3::new(20.0, 20.0, 10.0 + rise)).unwrap().mesh().unwrap();
        r.set_mesh(&device, 2, rise.to_bits(), &[Part { id: 2, mesh: &red, face_paint: &[] }]);
        let frame = Frame {
            view: glam::dcamera::rh::view::look_at_mat4(eye, DVec3::new(0.0, 0.0, 5.0), DVec3::Z),
            proj: glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0),
            style,
            batches: &batches,
            ..flat_frame(&[], &[], &[], &[])
        };
        let px = draw(&mut r, &device, &queue, SIZE, &frame);
        save(&px, SIZE, name);
        // Across the green cap, every pixel green.
        let reds = (0..SIZE[0])
            .flat_map(|x| (0..SIZE[1]).map(move |y| (x, y)))
            .filter(|&(x, y)| {
                let c = pixel(&px, SIZE[0], x, y);
                c[0] as i32 > c[1] as i32 + 60 && x.abs_diff(SIZE[0] / 2) < 6 && y.abs_diff(SIZE[1] / 2) < 4
            })
            .count();
        assert_eq!(reds, 0, "{name}: {reds} red pixels in the green cap");
    }
}

#[test]
fn hatches_run_across_a_cap_seen_at_a_slant() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // A wide slab running away from the eye, cut flat at z = 0, seen low: one pitch for its
    // whole cap, so its hatches run from the near end to the far one — as many crossing a row
    // near the eye as one far off (a pitch per pixel ended half of them on the way).
    let slab = Solid::new_box(DVec3::new(-100.0, 0.0, -5.0), DVec3::new(200.0, 300.0, 10.0)).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &slab, face_paint: &[] }]);
    let palette = [[0.05, 0.6, 0.05, 1.0]];
    let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
    let section = Some(Section { origin: DVec3::ZERO, normal: DVec3::Z });
    let style = Style { palette: &palette, section, cap_shade: 0.0, ..Style::default() };
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(0.0, -60.0, 40.0), DVec3::new(0.0, 150.0, 0.0), DVec3::Z);
    let (px, _) = shot(&mut r, &device, &queue, view, p, style);
    save(&px, SIZE, "section_slant");
    // The rows the cap crosses (green), and the hatches crossing each, its middle half.
    let green = |c: [u8; 4]| c[1] as i32 > c[0] as i32 + 40;
    let rows: Vec<u32> = (0..SIZE[1]).filter(|&y| (0..SIZE[0]).filter(|&x| green(pixel(&px, SIZE[0], x, y))).count() > 20).collect();
    assert!(rows.len() > 40, "the cap spans {} rows", rows.len());
    let lines = |y: u32| {
        let xs: Vec<u32> = (0..SIZE[0]).filter(|&x| green(pixel(&px, SIZE[0], x, y))).collect();
        let (lo, hi) = (xs[0], xs[xs.len() - 1]);
        let (lo, hi) = (lo + (hi - lo) / 4, hi - (hi - lo) / 4);
        let top = (lo..=hi).map(|x| pixel(&px, SIZE[0], x, y)[1]).max().unwrap();
        let dark: Vec<bool> = (lo..=hi).map(|x| pixel(&px, SIZE[0], x, y)[1] + 20 < top).collect();
        dark.windows(2).filter(|w| !w[0] && w[1]).count()
    };
    let (far, near) = (lines(rows[rows.len() / 5]), lines(rows[rows.len() * 4 / 5]));
    assert!(near >= 1 && far >= 1 && near.abs_diff(far) <= 1, "{near} hatches near the eye, {far} far off");
}

#[test]
fn a_section_caps_only_where_it_cuts() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // The plane lies between the eye and the cube: the cube is wholly kept, so it must look
    // as without a section — shaded, with its edges — not painted over as a cap.
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(30.0, -10.0, 8.0), DVec3::ZERO, DVec3::Z);
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let palette = [[0.05, 0.6, 0.05, 1.0]];
    let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
    let section = Some(Section { origin: DVec3::new(15.0, 0.0, 0.0), normal: DVec3::X });
    let style = Style { palette: &palette, section, ..Style::default() };
    let (plain, _) = shot(&mut r, &device, &queue, view, p, Style { section: None, ..style });
    let (cut, _) = shot(&mut r, &device, &queue, view, p, style);
    save(&cut, SIZE, "section_kept");
    save(&plain, SIZE, "section_kept_plain");
    // Its edges all show (dark ink)…
    let ink = |px: &[u8]| px.chunks(4).filter(|p| p[..3].iter().all(|c| *c < 60)).count();
    assert!(ink(&cut) * 100 >= ink(&plain) * 95, "edges lost: {} ink pixels, {} uncut", ink(&cut), ink(&plain));
    // …and its faces are not painted over: only a sliver along the outline may differ, where
    // a back face already shows through between the edge's samples.
    let covered = plain.chunks(4).filter(|p| p[..3] != [255, 255, 255]).count();
    let differ = plain.chunks(4).zip(cut.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 2)).count();
    assert!(differ * 100 < covered * 2, "{differ} of {covered} pixels differ from the uncut picture");
}

#[test]
fn a_ghost_shows_what_it_holds() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    // A large blank around a small red tool.
    let blank = Solid::new_box(DVec3::splat(-8.0), DVec3::splat(16.0)).unwrap().mesh().unwrap();
    let tool = Solid::new_box(DVec3::splat(-2.0), DVec3::splat(4.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &blank, face_paint: &[] }]);
    r.set_mesh(&device, 2, 1, &[Part { id: 2, mesh: &tool, face_paint: &[] }]);
    let red = [[0.8, 0.02, 0.02, 1.0]];
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let shoot = |r: &mut Renderer, ghost: bool| {
        let batches = [
            Batch { ghost, ..Batch::new(1, vec![Placement::new(DMat4::IDENTITY)]) },
            Batch::new(2, vec![Placement { material: 0, ..Placement::new(DMat4::IDENTITY) }]),
        ];
        let frame = Frame {
            view: front_view(),
            proj,
            style: Style { palette: &red, ..Style::default() },
            batches: &batches,
            ..flat_frame(&[], &[], &[], &[])
        };
        draw(r, &device, &queue, SIZE, &frame)
    };
    let centre = |px: &[u8]| pixel(px, SIZE[0], SIZE[0] / 2, SIZE[1] / 2);
    let solid = shoot(&mut r, false);
    let ghost = shoot(&mut r, true);
    save(&ghost, SIZE, "ghost");
    // Opaque, the blank hides the tool; a ghost, it shows it, red.
    let [sr, sg, _, _] = centre(&solid);
    assert!(sr.abs_diff(sg) < 30, "{:?}", centre(&solid));
    let [gr, gg, gb, _] = centre(&ghost);
    assert!(gr > gg + 60 && gr > gb + 60, "{:?}", centre(&ghost));
}

#[test]
fn faint_edges_are_see_through() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let mesh = Solid::new_box(DVec3::splat(-8.0), DVec3::splat(16.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &mesh, face_paint: &[] }]);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let shoot = |r: &mut Renderer, faint_edges: bool| {
        let batches = [Batch { ghost: true, faint_edges, ..Batch::new(1, vec![Placement::new(DMat4::IDENTITY)]) }];
        let frame = Frame { view: front_view(), proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
        draw(r, &device, &queue, SIZE, &frame)
    };
    // The darkest pixel: an edge's.
    let darkest = |px: &[u8]| px.chunks(4).map(|p| p[..3].iter().copied().max().unwrap()).min().unwrap();
    let solid = darkest(&shoot(&mut r, false));
    let faint = shoot(&mut r, true);
    save(&faint, SIZE, "faint_edges");
    let faint = darkest(&faint);
    // Black edges, opaque; at a third of their opacity over white, much lighter (still drawn).
    assert!(solid < 80, "{solid}");
    assert!(faint > solid + 70 && faint < 235, "{solid} → {faint}");
}

#[test]
fn faces_only_draws_no_edge() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let mesh = Solid::new_cylinder(DVec3::new(0.0, 0.0, -8.0), 8.0, 16.0).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &mesh, face_paint: &[] }]);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let shoot = |r: &mut Renderer, faces_only: bool| {
        let batches = [Batch { ghost: true, faces_only, ..Batch::new(1, vec![Placement::new(DMat4::IDENTITY)]) }];
        let frame = Frame { view: front_view(), proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
        draw(r, &device, &queue, SIZE, &frame)
    };
    // The edges' and silhouettes' pixels: the dark ones.
    let inked = |px: &[u8]| px.chunks(4).filter(|p| p[..3].iter().all(|c| *c < 100)).count();
    let edged = inked(&shoot(&mut r, false));
    let bare = shoot(&mut r, true);
    save(&bare, SIZE, "faces_only");
    assert!(edged > 100, "{edged}");
    assert_eq!(inked(&bare), 0, "the faces alone, see-through");
}

#[test]
fn dashed_edges_leave_gaps() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let mesh = Solid::new_box(DVec3::splat(-8.0), DVec3::splat(16.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &mesh, face_paint: &[] }]);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let shoot = |r: &mut Renderer, dashed_edges: bool| {
        let batches = [Batch { ghost: true, dashed_edges, ..Batch::new(1, vec![Placement::new(DMat4::IDENTITY)]) }];
        let frame = Frame { view: front_view(), proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
        draw(r, &device, &queue, SIZE, &frame)
    };
    // The edges' pixels: the dark ones.
    let inked = |px: &[u8]| px.chunks(4).filter(|p| p[..3].iter().all(|c| *c < 100)).count();
    let solid = inked(&shoot(&mut r, false));
    let dashed = shoot(&mut r, true);
    save(&dashed, SIZE, "dashed_edges");
    let dashed = inked(&dashed);
    // About their dash's share of the period inked, never none.
    assert!(solid > 100, "{solid}");
    assert!(dashed * 10 > solid * 4 && dashed * 10 < solid * 8, "{solid} → {dashed}");
}

/// A linked body's dashes lie on its edges: the view panned by a part of their period, they move
/// with the body instead of staying where they were on screen.
#[test]
fn dashed_edges_keep_their_dashes_as_the_view_moves() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let mesh = Solid::new_cylinder(DVec3::new(0.0, 0.0, -40.0), 60.0, 80.0).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &mesh, face_paint: &[] }]);
    // A pixel a unit, seen from above at an angle.
    const SIZE: [u32; 2] = [200, 200];
    let proj = glam::camera::rh::proj::directx::orthographic(-100.0, 100.0, -100.0, 100.0, 1000.0, 1.0);
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(120.0, -300.0, 260.0), DVec3::ZERO, DVec3::Z);
    let mut shoot = |pan: f64| {
        let batches = [Batch { ghost: true, dashed_edges: true, ..Batch::new(1, vec![Placement::new(DMat4::IDENTITY)]) }];
        let view = DMat4::from_translation(DVec3::new(pan, 0.0, 0.0)) * view;
        let frame = Frame { view, proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
        draw(&mut r, &device, &queue, SIZE, &frame)
    };
    const PAN: u32 = 3;
    let (still, panned) = (shoot(0.0), shoot(PAN.into()));
    save(&still, SIZE, "dashed_edges_still");
    save(&panned, SIZE, "dashed_edges_panned");
    // The two outlines of its side (no length along them: dashed on screen) are left out.
    let (mut inked, mut moved) = (0, 0);
    for y in 0..SIZE[1] {
        for x in 45..SIZE[0] - 45 {
            let (a, b) = (pixel(&still, SIZE[0], x, y)[0], pixel(&panned, SIZE[0], x + PAN, y)[0]);
            inked += u32::from(a < 100);
            moved += u32::from(a.abs_diff(b) > 60);
        }
    }
    assert!(inked > 100, "{inked}");
    assert!(moved * 20 < inked, "{moved} pixels changed for {inked} inked");
}

/// Looking down -Z, a pixel a unit, the plane z = 0 at depth 10 in a 5–15 range, 200 × 40 px:
/// the size, view and projection, and a black line dashed by 5 laid `lay`, across the picture
/// from 50 px left of it; where the device clamps depth, past the depth range.
fn dashed_line(device: &wgpu::Device, lay: Lay) -> ([u32; 2], DMat4, glam::Mat4, Line) {
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(0.0, 0.0, 10.0), DVec3::ZERO, DVec3::Y);
    let proj = glam::camera::rh::proj::directx::orthographic(-100.0, 100.0, -20.0, 20.0, 15.0, 5.0);
    let clamped = device.features().contains(wgpu::Features::DEPTH_CLIP_CONTROL);
    let z = if clamped { 1000.0 } else { 2.0 };
    let line = Line {
        a: DVec3::new(-150.0, 0.0, -z),
        b: DVec3::new(150.0, 0.0, z),
        color: [0.0, 0.0, 0.0, 1.0],
        dash: Some(Dash::even(5.0, lay)),
        width: LINE_WIDTH,
    };
    ([200, 40], view, proj, line)
}

/// A dashed line on screen (a guide's): dashes and gaps as long as asked, the pattern where it
/// is said to be at the line's start. Where the device clamps depth, past the parallel
/// projection's depth range too.
#[test]
fn dashed_lines_are_dashed_on_screen() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let (size, view, proj, line) = dashed_line(&device, Lay::Screen(2.0));
    let frame = Frame { view, proj, lines: &[line], ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "dashes_on_screen");
    // The line starts 50 px left of the picture: at pixel x, the pattern is at 2 + 50 + x. It
    // runs between two rows of pixels: each takes half its ink.
    let ink = |x: u32| (19..=20).map(|y| pixel(&px, size[0], x, y)[0]).min().unwrap();
    let (mut dashes, mut gaps) = (0, 0);
    for x in 5..195 {
        let at = (2.0 + 50.0 + x as f64 + 0.5).rem_euclid(10.0);
        if (1.0..4.0).contains(&at) {
            assert!(ink(x) < 200, "no dash at {x} ({at}): {}", ink(x));
            dashes += 1;
        } else if (6.0..9.0).contains(&at) {
            assert!(ink(x) > 230, "no gap at {x} ({at}): {}", ink(x));
            gaps += 1;
        }
    }
    assert!(dashes > 40 && gaps > 40, "{dashes} {gaps}");
}

/// A dashed line: its dashes laid on it in model units, from the phase asked at its start, the
/// period the power of two nearest to the pattern's length at the view's focus. Where the
/// device clamps depth, past the parallel projection's depth range too (the line then running
/// steeply away: many model units a pixel).
#[test]
fn dashed_lines_are_laid_in_model_units() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let (size, view, proj, line) = dashed_line(&device, Lay::Model(2.0));
    let frame = Frame {
        view,
        proj,
        lines: &[line],
        // A point at the focus: the line's model units a pixel.
        model_per_point: line.a.distance(line.b) / 300.0,
        ..flat_frame(&[], &[], &[], &[])
    };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "dashes");
    // The line starts 50 px left of the picture, `k` model units a pixel (as at the focus): at
    // pixel x, the pattern is at 2 + (50 + x)·k, its period (model units) the power of two
    // nearest to 10 k.
    // It runs between two rows of pixels: each takes half its ink.
    let k = line.a.distance(line.b) / 300.0;
    let period = 2f64.powf((10.0 * k).log2().round());
    let on_screen = period / k;
    assert!(on_screen > 10.0 / 2f64.sqrt() && on_screen < 10.0 * 2f64.sqrt(), "{on_screen}");
    let ink = |x: u32| (19..=20).map(|y| pixel(&px, size[0], x, y)[0]).min().unwrap();
    let (mut dashes, mut gaps) = (0, 0);
    for x in 5..195 {
        // Where the pixel is in its period, on screen.
        let at = (2.0 + (50.0 + x as f64 + 0.5) * k).rem_euclid(period) / k;
        let half = on_screen / 2.0;
        if (1.0..half - 1.0).contains(&at) {
            assert!(ink(x) < 200, "no dash at {x} ({at}): {}", ink(x));
            dashes += 1;
        } else if (half + 1.0..on_screen - 1.0).contains(&at) {
            assert!(ink(x) > 230, "no gap at {x} ({at}): {}", ink(x));
            gaps += 1;
        }
    }
    assert!(dashes > 40 && gaps > 40, "{dashes} {gaps}");
}

/// A box outline: its edges dashed from every corner (the corners inked), its inside left
/// alone. One instance per box.
#[test]
fn box_outlines_are_dashed_from_their_corners() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    // Looking down -Z, a pixel a unit; the box 160 × 30 px, centred, flat at z = 0..1.
    let size = [200, 40];
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(0.0, 0.0, 10.0), DVec3::ZERO, DVec3::Y);
    let proj = glam::camera::rh::proj::directx::orthographic(-100.0, 100.0, -20.0, 20.0, 15.0, 5.0);
    let outline = BoxOutline {
        dash: Some(Dash::even(5.0, Lay::Model(0.0))),
        ..BoxOutline::new(
            DMat4::from_translation(DVec3::new(-80.0, -15.0, 0.0)) * DMat4::from_scale(DVec3::new(160.0, 30.0, 1.0)),
            [0.0, 0.0, 0.0, 1.0],
            LINE_WIDTH,
        )
    };
    let frame = Frame { view, proj, boxes: &[outline], ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "box_outline");
    // Picture rows run down: the box spans x 20..180, y 5..35.
    let ink = |x: u32, y: u32| pixel(&px, size[0], x, y)[0];
    for (x, y) in [(21u32, 5u32), (178, 5), (21, 34), (178, 34)] {
        let near = (x.saturating_sub(1)..=x + 1).flat_map(|x| (y.saturating_sub(1)..=y + 1).map(move |y| ink(x, y))).min().unwrap();
        assert!(near < 150, "corner ({x}, {y}) not inked: {near}");
    }
    assert!(ink(100, 20) > 240, "inside inked: {}", ink(100, 20));
    // Along the top edge, dashes and gaps.
    let row: Vec<u8> = (25..95).map(|x| (4..=6).map(|y| ink(x, y)).min().unwrap()).collect();
    assert!(row.iter().any(|v| *v < 150) && row.iter().any(|v| *v > 230), "{row:?}");
}

/// A fill is drawn in the scene: hidden behind a part, blended over the background.
#[test]
fn fills_hide_behind_faces() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])];
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    // A large red plane under the cube.
    let c = |x: f64, y: f64| DVec3::new(x, y, -20.0);
    let plane = [Fill::polygon(vec![c(-500.0, -500.0), c(500.0, -500.0), c(500.0, 500.0), c(-500.0, 500.0)], [1.0, 0.0, 0.0, 0.5])];
    let shoot = |r: &mut Renderer, fills: &[Fill]| {
        let frame = Frame { view: front_view(), proj, batches: &batches, fills, ..flat_frame(&[], &[], &[], &[]) };
        draw(r, &device, &queue, SIZE, &frame)
    };
    let plain = shoot(&mut r, &[]);
    let filled = shoot(&mut r, &plane);
    save(&filled, SIZE, "fill");
    let at = |px: &[u8], x, y| pixel(px, SIZE[0], x, y);
    // The cube hides the plane; below it, the plane tints the background.
    assert_eq!(at(&plain, 160, 100), at(&filled, 160, 100));
    let [r0, g0, b0, _] = at(&filled, 160, SIZE[1] - 5);
    assert!(r0 > 200 && g0 < 220 && b0 < 220 && r0 > g0 + 30, "{:?}", [r0, g0, b0]);
}

/// An x-ray line (a move's): plain where it is seen (in the depth-tested lines), dashed where
/// a face hides it (in the hidden lines).
#[test]
fn x_ray_lines_are_dashed_behind_faces() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    // Looking down -Z, a pixel a unit; a slab 40 px wide over the middle of a red line.
    let size = [200, 40];
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(0.0, 0.0, 10.0), DVec3::ZERO, DVec3::Y);
    let proj = glam::camera::rh::proj::directx::orthographic(-100.0, 100.0, -20.0, 20.0, 15.0, 5.0);
    let slab = Solid::new_box(DVec3::new(-20.0, -15.0, -2.0), DVec3::new(40.0, 30.0, 4.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &slab, face_paint: &[] }]);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])];
    let line = Line {
        a: DVec3::new(-90.0, 0.0, -4.0),
        b: DVec3::new(90.0, 0.0, -4.0),
        color: [1.0, 0.0, 0.0, 1.0],
        dash: None,
        width: BOLD_WIDTH,
    };
    let hidden = Line { dash: Some(Dash::even(4.0, Lay::Model(0.0))), ..line };
    let frame = Frame { view, proj, batches: &batches, lines: &[line], hidden_lines: &[hidden], ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "x_ray");
    let red = |x: u32| {
        (19..=20).any(|y| {
            let [r, g, b, _] = pixel(&px, size[0], x, y);
            r > 180 && g < 90 && b < 90
        })
    };
    // Seen: plain, every pixel.
    assert!((15..75).chain(125..185).all(red), "a gap where the line is seen");
    // Behind the slab: dashes and gaps.
    let hidden: Vec<bool> = (84..116).map(red).collect();
    assert!(hidden.iter().any(|r| *r) && hidden.iter().any(|r| !*r), "{hidden:?}");
}

/// A faint line (a guide outside the context): blended over the face it lies on, so it takes
/// its colour, rather than mixed with the background; hidden behind faces.
#[test]
fn faint_lines_blend_over_faces() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    // Looking down -Z, a pixel a unit, on a black background; a slab 40 px wide.
    let size = [200, 40];
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(0.0, 0.0, 10.0), DVec3::ZERO, DVec3::Y);
    let proj = glam::camera::rh::proj::directx::orthographic(-100.0, 100.0, -20.0, 20.0, 15.0, 5.0);
    let slab = Solid::new_box(DVec3::new(-20.0, -15.0, -2.0), DVec3::new(40.0, 30.0, 4.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &slab, face_paint: &[] }]);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])];
    let line = |y: f64, z: f64| Line {
        a: DVec3::new(-90.0, y, z),
        b: DVec3::new(90.0, y, z),
        color: [1.0, 0.0, 0.0, 0.5],
        dash: None,
        width: BOLD_WIDTH,
    };
    // On the slab's top face, and under the slab.
    let faint = [line(0.0, 2.0), line(8.0, -4.0)];
    let shoot = |r: &mut Renderer, faint_lines: &[Line]| {
        let frame = Frame { view, proj, background: [0.0, 0.0, 0.0], batches: &batches, faint_lines, ..flat_frame(&[], &[], &[], &[]) };
        draw(r, &device, &queue, size, &frame)
    };
    let plain = shoot(&mut r, &[]);
    let px = shoot(&mut r, &faint);
    save(&px, size, "faint_lines");
    let at = |px: &[u8], x, y| pixel(px, size[0], x, y);
    // Over the background: half red on black.
    let [r0, g0, b0, _] = at(&px, 40, 20);
    assert!(r0 > 120 && g0 < 30 && b0 < 30, "{:?}", [r0, g0, b0]);
    // On the face: half red on the face's light colour.
    let [r1, g1, b1, _] = at(&px, 100, 20);
    assert!(r1 > g1 + 30 && g1 > 120 && b1 > 120, "{:?}", [r1, g1, b1]);
    // Under the slab: hidden.
    assert_eq!(at(&plain, 100, 12), at(&px, 100, 12));
}

/// A frame looking down -Z from z = 10, a pixel a unit, 200 × 40 px, its depth range z = 9
/// to -30: `lines`, `boxes`, `fills` and the slab `batches` drawn on white. The tests' other
/// frames start from it, setting what they change.
fn flat_frame<'a>(batches: &'a [Batch], lines: &'a [Line], boxes: &'a [BoxOutline], fills: &'a [Fill]) -> Frame<'a> {
    let view = glam::dcamera::rh::view::look_at_mat4(DVec3::new(0.0, 0.0, 10.0), DVec3::ZERO, DVec3::Y);
    let proj = glam::camera::rh::proj::directx::orthographic(-100.0, 100.0, -20.0, 20.0, 40.0, 1.0);
    Frame { lines, boxes, fills, ..Frame::new(view, proj, [1.0, 1.0, 1.0], Style::default(), batches, 1.0) }
}

/// A slab over the middle of the view: x and y in ±20 × ±15, z in ±2.
fn slab(r: &mut Renderer, device: &wgpu::Device) -> [Batch; 1] {
    let slab = Solid::new_box(DVec3::new(-20.0, -15.0, -2.0), DVec3::new(40.0, 30.0, 4.0)).unwrap().mesh().unwrap();
    r.set_mesh(device, 1, 1, &[Part { id: 1, mesh: &slab, face_paint: &[] }]);
    [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])]
}

/// A line's ink at column `x` of the rows `rows` (the darkest red channel).
fn ink_at(px: &[u8], x: u32, rows: std::ops::RangeInclusive<u32>) -> u8 {
    rows.map(|y| pixel(px, 200, x, y)[0]).min().unwrap()
}

/// A pattern of more than a dash: dash, gap, dot, gap (Kuix's dash-dot-dash), each where it
/// should be.
#[test]
fn dash_dot_lines_follow_their_pattern() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let line = Line {
        a: DVec3::new(-150.0, 0.0, 0.0),
        b: DVec3::new(150.0, 0.0, 0.0),
        color: [0.0, 0.0, 0.0, 1.0],
        dash: Some(Dash { pattern: [8.0, 3.0, 2.0, 3.0], lay: Lay::Model(0.0) }),
        width: LINE_WIDTH,
    };
    let px = draw(&mut r, &device, &queue, [200, 40], &flat_frame(&[], &[line], &[], &[]));
    save(&px, [200, 40], "dash_dot");
    let (mut seen, mut dots) = (0, 0);
    for x in 5..195 {
        // The line starts 50 px left of the picture.
        let at = (50.0 + x as f64 + 0.5).rem_euclid(16.0);
        let ink = ink_at(&px, x, 19..=20);
        if (1.0..7.0).contains(&at) {
            assert!(ink < 200, "no dash at {x} ({at}): {ink}");
            seen += 1;
        } else if (11.4..12.6).contains(&at) {
            assert!(ink < 200, "no dot at {x} ({at}): {ink}");
            dots += 1;
        } else if (8.6..10.4).contains(&at) || (13.6..15.4).contains(&at) {
            assert!(ink > 230, "no gap at {x} ({at}): {ink}");
        }
    }
    assert!(seen > 40 && dots > 8, "{seen} {dots}");
}

/// An anchored dashed line starts and ends with a dash, whatever its length; its pattern
/// barely stretched.
#[test]
fn anchored_dashes_start_and_end_the_line() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    for end in [70.3, 74.0, 77.1, 80.6] {
        let line = Line {
            a: DVec3::new(-83.3, 0.0, 0.0),
            b: DVec3::new(end, 0.0, 0.0),
            color: [0.0, 0.0, 0.0, 1.0],
            dash: Some(Dash::even(5.0, Lay::Anchored)),
            width: LINE_WIDTH,
        };
        let px = draw(&mut r, &device, &queue, [200, 40], &flat_frame(&[], &[line], &[], &[]));
        let first = (100.0 - 83.3 + 1.0) as u32;
        let last = (100.0 + end - 1.0) as u32;
        assert!(ink_at(&px, first, 19..=20) < 200, "{end}: no dash at the start");
        assert!(ink_at(&px, last, 19..=20) < 200, "{end}: no dash at the end");
        // Dashes and gaps between.
        let gaps = (first..=last).filter(|x| ink_at(&px, *x, 19..=20) > 230).count();
        assert!((60..=90).contains(&gaps), "{end}: {gaps} gap pixels");
    }
}

/// A box under a slab, tilted so that its four edges along X fall apart on screen: in the
/// scene, the slab hides them; with `shell_on_top`, the edges of its faces turned to the eye
/// are drawn over the slab, the back one (of no such face) stays hidden.
#[test]
fn box_fronts_are_drawn_over_the_scene() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let batches = slab(&mut r, &device);
    // The unit cube 120 × 10 × 6, turned 30° about X, below the slab.
    let transform = DMat4::from_translation(DVec3::new(-60.0, 0.0, -20.0))
        * DMat4::from_rotation_x(30f64.to_radians())
        * DMat4::from_scale(DVec3::new(120.0, 10.0, 6.0));
    let plain = BoxOutline::new(transform, [0.0, 0.0, 0.0, 1.0], LINE_WIDTH);
    // The edges along X by their corner (y, z): screen rows from the world y.
    let row = |y: f64, z: f64| {
        let p = transform.transform_point3(DVec3::new(0.0, y, z));
        (20.0 - p.y).floor() as u32
    };
    let rows = |y, z| row(y, z).saturating_sub(1)..=row(y, z) + 1;
    let exposed = [(1.0, 1.0), (0.0, 1.0), (1.0, 0.0)];
    let back = (0.0, 0.0);
    for shell in [false, true] {
        let b = BoxOutline { shell_on_top: shell, ..plain };
        let px = draw(&mut r, &device, &queue, [200, 40], &flat_frame(&batches, &[], &[b], &[]));
        save(&px, [200, 40], if shell { "box_front" } else { "box_hidden" });
        // Beside the slab, every edge is seen.
        for (y, z) in exposed.iter().chain([&back]) {
            assert!(ink_at(&px, 50, rows(*y, *z)) < 170, "shell {shell}: edge {y} {z} not seen beside the slab");
        }
        // Under it, only the exposed faces' edges, and only drawn over the scene.
        for (y, z) in exposed {
            let ink = ink_at(&px, 100, rows(y, z));
            assert_eq!(ink < 170, shell, "shell {shell}: edge {y} {z} under the slab: {ink}");
            assert!(shell || ink > 200, "shell {shell}: edge {y} {z} under the slab: {ink}");
        }
        assert!(ink_at(&px, 100, rows(back.0, back.1)) > 200, "shell {shell}: the back edge is drawn over the slab");
    }
}

/// A box drawn by its corners: each edge only so far from its ends.
#[test]
fn box_corners_stop_short_of_the_middle() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let outline = BoxOutline {
        corners: Some(10.0),
        ..BoxOutline::new(
            DMat4::from_translation(DVec3::new(-80.0, -15.0, 0.0)) * DMat4::from_scale(DVec3::new(160.0, 30.0, 1.0)),
            [0.0, 0.0, 0.0, 1.0],
            LINE_WIDTH,
        )
    };
    let px = draw(&mut r, &device, &queue, [200, 40], &flat_frame(&[], &[], &[outline], &[]));
    save(&px, [200, 40], "box_corners");
    // The top edge (row 5): inked near its ends, not past 10 px from them.
    assert!(ink_at(&px, 25, 4..=5) < 200 && ink_at(&px, 175, 4..=5) < 200);
    assert!((32..168).all(|x| ink_at(&px, x, 4..=5) > 230));
}

/// Fills over the scene show over a slab; with `cull_back`, a triangle whose back is turned to
/// the eye is left out, one whose front is drawn.
#[test]
fn fills_over_the_scene_and_their_backs() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let batches = slab(&mut r, &device);
    let c = |x: f64, y: f64, z: f64| DVec3::new(x, y, z);
    let red = [1.0, 0.0, 0.0, 0.5];
    let under = c(0.0, 0.0, -10.0);
    let fills = [
        // Under the slab, over the scene.
        Fill {
            over: true,
            ..Fill::polygon(
                vec![under + c(-5.0, -5.0, 0.0), under + c(5.0, -5.0, 0.0), under + c(5.0, 5.0, 0.0), under + c(-5.0, 5.0, 0.0)],
                red,
            )
        },
        // Counter-clockwise seen from the eye (its front), then clockwise (its back).
        Fill {
            triangles: true,
            cull_back: true,
            ..Fill::polygon(vec![c(-80.0, -10.0, 0.0), c(-60.0, -10.0, 0.0), c(-70.0, 10.0, 0.0)], red)
        },
        Fill { triangles: true, cull_back: true, ..Fill::polygon(vec![c(60.0, -10.0, 0.0), c(70.0, 10.0, 0.0), c(80.0, -10.0, 0.0)], red) },
    ];
    let px = draw(&mut r, &device, &queue, [200, 40], &flat_frame(&batches, &[], &[], &fills));
    save(&px, [200, 40], "fills_over");
    let reddish = |x, y| {
        let [r, g, b, _] = pixel(&px, 200, x, y);
        r as i32 > g as i32 + 40 && r as i32 > b as i32 + 40
    };
    assert!(reddish(100, 20), "the fill over the scene is hidden by the slab");
    assert!(reddish(30, 22), "the front of the triangle is not drawn");
    assert!(!reddish(170, 22), "the back of the triangle is drawn");
}

#[test]
fn hatch_directions_spread_over_the_keys() {
    // Ids go by fours in a document (part, body, body occurrence, occurrence): every direction
    // still comes, about as often.
    let mut count = [0usize; HATCH_DIRECTIONS as usize];
    for key in (4..4 * 600).step_by(4) {
        count[hatch_of(key) as usize] += 1;
    }
    assert!(count.iter().all(|&n| (70..=130).contains(&n)), "{count:?}");
}

/// Where the world point `p` falls in a picture of `size` drawn with `proj` from camera space
/// (pixels, rows running down).
fn on_picture(proj: Mat4, size: [u32; 2], p: DVec3) -> [f64; 2] {
    let c = proj.as_dmat4() * p.extend(1.0);
    [(c.x / c.w + 1.0) / 2.0 * size[0] as f64, (1.0 - c.y / c.w) / 2.0 * size[1] as f64]
}

/// The segment `a`..`b` (camera space) dashed `dash` / `gap` pixels, anchored with `tail` of a
/// dash at `b` (a whole one for a line, half for a box's half edge): its dashes and gaps laid
/// evenly on the segment itself — in perspective, shorter on screen as it runs away —, or
/// evenly on screen (`on_screen`), their count set by its length on screen.
#[allow(clippy::too_many_arguments)]
fn assert_dashes_on_segment(px: &[u8], size: [u32; 2], proj: Mat4, a: DVec3, b: DVec3, dash: f64, gap: f64, tail: f64, on_screen: bool) {
    let dist = |p: [f64; 2], q: [f64; 2]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
    let len = dist(on_picture(proj, size, a), on_picture(proj, size, b));
    let period = dash + gap;
    let span = ((len - tail) / period).round().max(0.0) * period + tail;
    let ink = |[x, y]: [f64; 2]| {
        let (x, y) = (x as i64, y as i64);
        (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| pixel(px, size[0], x as u32, y as u32)[0])).min().unwrap()
    };
    let (mut u, mut on, mut checked) = (0.0, true, [0, 0]);
    while u < span - 1e-9 {
        let end = (u + if on { dash } else { gap }).min(span);
        let at = |u: f64| match on_screen {
            true => {
                let (p, q) = (on_picture(proj, size, a), on_picture(proj, size, b));
                [p[0] + (q[0] - p[0]) * u / span, p[1] + (q[1] - p[1]) * u / span]
            }
            false => on_picture(proj, size, a.lerp(b, u / span)),
        };
        // Long enough on screen to look into its middle.
        if dist(at(u), at(end)) >= 8.0 {
            let mid = at((u + end) / 2.0);
            let v = ink(mid);
            if on {
                assert!(v < 200, "no dash at {u:.1}..{end:.1} of {span:.1} ({mid:?}): {v}");
            } else {
                assert!(v > 230, "no gap at {u:.1}..{end:.1} of {span:.1} ({mid:?}): {v}");
            }
            checked[on as usize] += 1;
        }
        (u, on) = (end, !on);
    }
    assert!(checked[0] >= 2 && checked[1] >= 2, "{checked:?} gaps and dashes checked, {len:.0} px");
}

/// Seen in perspective, a line running away keeps its dashes on itself (not evenly on screen):
/// they hold still on it as the view orbits. A box's edge running away has its dashes evenly on
/// screen, as long all along it.
#[test]
fn anchored_dashes_lie_on_the_line_in_perspective() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let size = [400, 400];
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, 1.0, 0.1);
    // The camera at the origin looking down -Z.
    fn frame<'a>(proj: Mat4, lines: &'a [Line], boxes: &'a [BoxOutline]) -> Frame<'a> {
        Frame { view: DMat4::IDENTITY, proj, ..flat_frame(&[], lines, boxes, &[]) }
    }
    let line = Line {
        a: DVec3::new(-1.0, -1.0, -4.0),
        b: DVec3::new(2.0, -1.0, -20.0),
        color: [0.0, 0.0, 0.0, 1.0],
        dash: Some(Dash::even(12.0, Lay::Anchored)),
        width: LINE_WIDTH,
    };
    let px = draw(&mut r, &device, &queue, size, &frame(proj, &[line], &[]));
    save(&px, size, "anchored_perspective");
    assert_dashes_on_segment(&px, size, proj, line.a, line.b, 12.0, 12.0, 12.0, false);

    // A box 2 × 2 × 32 running away: its near half edge from (-1, -1, -4).
    let outline = BoxOutline {
        dash: Some(Dash::even(12.0, Lay::Model(0.0))),
        ..BoxOutline::new(
            DMat4::from_translation(DVec3::new(-1.0, -1.0, -36.0)) * DMat4::from_scale(DVec3::new(2.0, 2.0, 32.0)),
            [0.0, 0.0, 0.0, 1.0],
            LINE_WIDTH,
        )
    };
    let px = draw(&mut r, &device, &queue, size, &frame(proj, &[], &[outline]));
    save(&px, size, "box_perspective");
    assert_dashes_on_segment(&px, size, proj, DVec3::new(-1.0, -1.0, -4.0), DVec3::new(-1.0, -1.0, -20.0), 12.0, 12.0, 6.0, true);
}

/// A box running behind the eye, its edges cut next to it: anchored dashes laid on screen from
/// the corner in front, a dash there, as long as they say (not spread over the length the cut end
/// lands at, millions of pixels away, too small to see).
#[test]
fn anchored_dashes_of_an_edge_running_behind_the_eye() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let size = [400, 400];
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, 1.0, 0.1);
    // A box 2 × 2 × 40 from z = -20 to z = 20, the eye at the origin looking down -Z.
    let outline = BoxOutline {
        dash: Some(Dash::even(12.0, Lay::Anchored)),
        ..BoxOutline::new(
            DMat4::from_translation(DVec3::new(-1.0, -1.0, -20.0)) * DMat4::from_scale(DVec3::new(2.0, 2.0, 40.0)),
            [0.0, 0.0, 0.0, 1.0],
            LINE_WIDTH,
        )
    };
    let frame = Frame { view: DMat4::IDENTITY, proj, ..flat_frame(&[], &[], std::slice::from_ref(&outline), &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "box_behind_the_eye");
    // The edge from the corner (-1, -1, -20) towards the eye, on screen.
    let corner = on_picture(proj, size, DVec3::new(-1.0, -1.0, -20.0));
    let toward = on_picture(proj, size, DVec3::new(-1.0, -1.0, -2.0));
    let dir = [toward[0] - corner[0], toward[1] - corner[1]];
    let n = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt();
    let px = &px;
    let ink = |u: f64| {
        let (x, y) = ((corner[0] + dir[0] / n * u) as i64, (corner[1] + dir[1] / n * u) as i64);
        (x - 1..=x + 1).flat_map(|x| (y - 1..=y + 1).map(move |y| pixel(px, size[0], x as u32, y as u32)[0])).min().unwrap()
    };
    let mut checked = 0;
    // 12 px dashes and gaps from the corner, to the picture's edge.
    for k in 0..8 {
        let mid = k as f64 * 12.0 + 6.0;
        let v = ink(mid);
        if k % 2 == 0 {
            assert!(v < 200, "no dash at {mid} px from the corner: {v}");
        } else {
            assert!(v > 230, "no gap at {mid} px from the corner: {v}");
        }
        checked += 1;
    }
    assert_eq!(checked, 8);
}

/// A line dashed in model units, running away in perspective, seen from two views (an orbit):
/// one period all along it (the power of two nearest to the pattern's length at the focus), at
/// every point of it dash or gap as its phase there says — the same points of the line inked in
/// both views; where the dashes are a few pixels long, a lighter line.
#[test]
fn model_dashes_hold_still_on_a_line_as_the_view_orbits() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let size = [400, 400];
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, 1.0, 0.1);
    let (a, b, phase) = (DVec3::new(-1.0, -1.0, -4.0), DVec3::new(2.0, -1.0, -20.0), 3.7);
    let line = Line { a, b, color: [0.0, 0.0, 0.0, 1.0], dash: Some(Dash::even(5.0, Lay::Model(phase))), width: LINE_WIDTH };
    // 10 points at the focus: 0.5 model units, a period of 0.5.
    const MPP: f64 = 0.05;
    let period = 0.5;
    let mut checked = 0;
    for (i, view) in [DMat4::IDENTITY, DMat4::from_rotation_y(0.08) * DMat4::from_rotation_x(-0.05)].into_iter().enumerate() {
        let frame = Frame { view, proj, model_per_point: MPP, ..flat_frame(&[], std::slice::from_ref(&line), &[], &[]) };
        let px = draw(&mut r, &device, &queue, size, &frame);
        save(&px, size, &format!("model_dashes_{i}"));
        let mut faded = false;
        let at = |t: f64| on_picture(proj, size, view.transform_point3(a.lerp(b, t)));
        let len = a.distance(b);
        for k in 1..2000 {
            let t = k as f64 / 2000.0;
            let [x, y] = at(t);
            // Model units a pixel along the line there.
            let [x1, y1] = at(t + 1e-4);
            let per_px = len * 1e-4 / ((x1 - x).powi(2) + (y1 - y).powi(2)).sqrt();
            let (xi, yi) = (x as i64, y as i64);
            let ink = (xi - 1..=xi + 1)
                .flat_map(|x| (yi - 1..=yi + 1).map(move |y| (x, y)))
                .map(|(x, y)| pixel(&px, size[0], x as u32, y as u32)[0])
                .min()
                .unwrap();
            if period / per_px < 3.0 {
                // Faded: a lighter line, neither ink nor gap.
                assert!(ink > 40 && ink < 230, "view {i}: not faded at {t}: {ink}");
                faded = true;
                continue;
            }
            if period / per_px < 6.0 {
                continue; // fading
            }
            let u = (phase + t * len).rem_euclid(period);
            // Away from the dash's ends by more than the pixels looked at.
            let edge = u.min((u - period / 2.0).abs()).min(period - u) / per_px;
            if edge < 2.5 || !(2.0..398.0).contains(&x) || !(2.0..398.0).contains(&y) {
                continue;
            }
            if u < period / 2.0 {
                assert!(ink < 200, "view {i}: no dash at {t} ({x:.1}, {y:.1}): {ink} u {u:.4} edge {edge:.2}");
            } else {
                assert!(ink > 230, "view {i}: no gap at {t} ({x:.1}, {y:.1}): {ink} u {u:.4} edge {edge:.2}");
            }
            checked += 1;
        }
        assert!(faded, "view {i}: never faded");
    }
    assert!(checked > 100, "{checked} points checked");
}

#[test]
fn a_picture_leaves_the_viewport_as_it_was() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let p = Placement::new(DMat4::IDENTITY);
    let (view_before, _) = shot(&mut r, &device, &queue, front_view(), p, Style::default());

    // A small picture of the cube, on a dark background: the cube in its middle, the background
    // in its corner.
    let size = [64, 64];
    let picture = r.new_picture(&device, size);
    let batches = [Batch::new(1, vec![p])];
    let frame = Frame {
        view: front_view(),
        proj: glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, 1.0, 1.0),
        background: [0.0, 0.0, 0.0],
        batches: &batches,
        ..flat_frame(&[], &[], &[], &[])
    };
    r.render_picture(&device, &queue, &frame, &picture);
    let px = Readback::wait(&device, &queue, picture.texture()).unwrap().1;
    save(&px, size, "picture");
    assert_eq!(pixel(&px, 64, 1, 1), [0, 0, 0, 255], "the background");
    assert!(pixel(&px, 64, 32, 32)[0] > 100, "the cube: {:?}", pixel(&px, 64, 32, 32));

    // On a clear ground: its corner clear, the cube opaque.
    r.render_picture_clear(&device, &queue, &frame, &picture);
    let clear = Readback::wait(&device, &queue, picture.texture()).unwrap().1;
    assert_eq!(pixel(&clear, 64, 1, 1), [0, 0, 0, 0], "the ground clear");
    assert_eq!(pixel(&clear, 64, 32, 32), pixel(&px, 64, 32, 32), "the cube as on the dark ground");

    // The viewport's still frame is still not drawn again, its picture kept.
    let (view_after, drew) = shot(&mut r, &device, &queue, front_view(), p, Style::default());
    assert!(!drew, "the viewport's picture still the one drawn");
    assert_eq!(view_before, view_after);
}

/// A picture larger than a tile (docs/render/display.md#pictures) is the one drawn at once: its
/// faces, edges and lines run across the tiles without a seam.
#[test]
fn a_large_picture_is_drawn_by_tiles_without_a_seam() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])];
    let across = |z: f64, dash| Line {
        a: DVec3::new(-15.0, -9.0, z),
        b: DVec3::new(15.0, -9.0, z + 2.0),
        color: [0.8, 0.0, 0.0, 1.0],
        dash,
        width: 3.0,
    };
    let dash = Dash { pattern: [12.0, 6.0, 0.0, 0.0], lay: Lay::Screen(0.0) };
    let overlay = [across(0.0, None), across(3.0, Some(dash))];
    // Two tiles across, two down.
    let size = [2600, 2100];
    let frame = Frame {
        view: front_view(),
        proj: glam::camera::rh::proj::directx::perspective_infinite_reverse(0.5, size[0] as f32 / size[1] as f32, 1.0),
        batches: &batches,
        overlay: &overlay,
        ..flat_frame(&[], &[], &[], &[])
    };
    let picture = r.new_picture(&device, size);
    r.render_picture(&device, &queue, &frame, &picture);
    let tiled = Readback::wait(&device, &queue, picture.texture()).unwrap().1;
    save(&tiled, size, "tiled");
    let whole = draw(&mut r, &device, &queue, size, &frame);
    let ground = pixel(&whole, size[0], 0, 0);
    let drawn = whole.chunks(4).filter(|p| *p != ground).count();
    assert!(drawn > 500_000, "{drawn} pixels drawn");
    let differing = tiled.chunks(4).zip(whole.chunks(4)).filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 48)).count();
    assert!(differing < 200, "{differing} pixels differ");
}

/// What pictures are drawn in is bounded whatever their size, shared by those of every size, and
/// freed once asked.
#[test]
fn pictures_share_a_bounded_target() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let mut held = |size: [u32; 2]| {
        let picture = r.new_picture(&device, size);
        r.render_picture(&device, &queue, &flat_frame(&[], &[], &[], &[]), &picture);
        r.gpu_memory().pictures
    };
    let bytes = |w: u64, h: u64| 36 * w * h;
    assert_eq!(held([700, 300]), bytes(768, 512));
    assert_eq!(held([300, 500]), bytes(768, 512), "the same serves a smaller one");
    assert_eq!(held([300, 600]), bytes(768, 768), "grown on one side");
    assert_eq!(held([4096, 4096]), bytes(2048, 2048), "bounded");
    r.release_picture_targets();
    assert_eq!(r.gpu_memory().pictures, 0);
}

#[test]
fn a_texture_is_laid_on_the_faces_at_its_real_size() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
    // Black and white stripes across the image's width, 2 mm wide: 5 periods across a face.
    let side = TEXTURE_SIZE as usize;
    let mut stripes = vec![0u8; side * side * 4];
    for (i, px) in stripes.chunks_mut(4).enumerate() {
        let v = if (i % side) < side / 2 { 0 } else { 255 };
        px.copy_from_slice(&[v, v, v, 255]);
    }
    let levels = texture_levels(stripes);
    r.set_textures(&device, &queue, &[(7, levels.as_slice())]);
    let palette = [[0.8, 0.05, 0.05, 1.0]];
    let textures = [texture_entry(0, [2.0, 2.0], 0.0)];
    let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
    let (px, _) = shot(&mut r, &device, &queue, front_view(), p, Style { palette: &palette, textures: &textures, ..Style::default() });
    save(&px, SIZE, "texture_stripes");
    // Along a row across the face: dark and light, never the material's red.
    let row: Vec<[u8; 4]> = (130..190).map(|x| pixel(&px, SIZE[0], x, 100)).collect();
    assert!(row.iter().any(|c| c[0] < 60), "no dark stripe: {row:?}");
    assert!(row.iter().any(|c| c[0] > 150 && c[1] > 150), "no light stripe: {row:?}");
    assert!(row.iter().all(|c| (c[0] as i32) < c[1] as i32 + 60), "red shows: {row:?}");

    // Without its texture: the red again.
    let (px, _) = shot(&mut r, &device, &queue, front_view(), p, Style { palette: &palette, textures: &[NO_TEXTURE], ..Style::default() });
    let c = pixel(&px, SIZE[0], 160, 100);
    assert!(c[0] > c[1] + 60 && c[0] > c[2] + 60, "{c:?} is not red");
}

/// Edges behind a face stay hidden however far the view: a panel 2 mm behind an 18 mm one, seen
/// from so far that the front panel is a few pixels thick, in perspective and in parallel
/// projection — nothing of the back panel's edges inside the front face (they were pulled
/// through it by a share of their depth, docs/render/display.md#depth-of-lines).
#[test]
fn far_edges_behind_a_face_stay_hidden() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let front = Solid::new_box(DVec3::ZERO, DVec3::new(400.0, 18.0, 300.0)).unwrap().mesh().unwrap();
    let back = Solid::new_box(DVec3::new(50.0, 20.0, -20.0), DVec3::new(300.0, 18.0, 340.0)).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 0, &[Part { id: 1, mesh: &front, face_paint: &[] }]);
    r.set_mesh(&device, 2, 0, &[Part { id: 2, mesh: &back, face_paint: &[] }]);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)]), Batch::new(2, vec![Placement::new(DMat4::IDENTITY)])];
    let size = [800, 500];
    let aspect = size[0] as f32 / size[1] as f32;
    let target = DVec3::new(200.0, 20.0, 150.0);
    let dir = DVec3::new(-0.5, -1.0, 0.7).normalize();
    let perspective = glam::camera::rh::proj::directx::perspective_infinite_reverse(35f32.to_radians(), aspect, 1.0);
    for (name, dist, parallel) in [("far_hidden_perspective", 3500.0, false), ("far_hidden_parallel", 3500.0, true)] {
        let view = glam::dcamera::rh::view::look_at_mat4(target + dir * dist, target, DVec3::Z);
        let proj = if parallel {
            let h = dist as f32 * 0.6;
            // Reversed depth: the far plane first.
            glam::camera::rh::proj::directx::orthographic(-h * aspect, h * aspect, -h, h, dist as f32 + 1000.0, dist as f32 - 1000.0)
        } else {
            perspective
        };
        let frame = Frame { view, proj, batches: &batches, pixels_per_point: 2.0, ..flat_frame(&[], &[], &[], &[]) };
        let px = draw(&mut r, &device, &queue, size, &frame);
        save(&px, size, name);
        let to_px = |p: DVec3| {
            let c = proj.as_dmat4() * view * p.extend(1.0);
            let n = c.truncate() / c.w;
            ((n.x + 1.0) * 0.5 * size[0] as f64, (1.0 - n.y) * 0.5 * size[1] as f64)
        };
        // The front face (y = 0), 10 % in from its sides: no ink there.
        let mut inked = 0;
        for i in 1..40 {
            for j in 1..30 {
                let p = DVec3::new(40.0 + 320.0 * i as f64 / 40.0, 0.0, 30.0 + 240.0 * j as f64 / 30.0);
                let (x, y) = to_px(p);
                if pixel(&px, size[0], x.round() as u32, y.round() as u32)[0] < 120 {
                    inked += 1;
                }
            }
        }
        assert_eq!(inked, 0, "{name}: {inked} samples of the front face inked by the edges behind it");
    }
}

/// A part embedded in another, just behind its face (a concealed hinge's cup 5 mm behind a
/// door's face), seen from afar and at a glance, with the app's near plane (a thousandth of the
/// distance): nothing of it shows — the picture is the door's alone
/// (docs/render/display.md#depth-of-lines).
#[test]
fn embedded_edges_stay_hidden_far_away() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // The door's face at z = 0 (facing +Z), the cup from z = -19 to -5.
    let door = Solid::new_box(DVec3::new(0.0, 0.0, -19.0), DVec3::new(500.0, 600.0, 19.0)).unwrap().mesh().unwrap();
    let cup = Solid::new_cylinder(DVec3::new(150.0, 300.0, -19.0), 17.0, 14.0).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 0, &[Part { id: 1, mesh: &door, face_paint: &[] }]);
    r.set_mesh(&device, 2, 0, &[Part { id: 2, mesh: &cup, face_paint: &[] }]);
    let both = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)]), Batch::new(2, vec![Placement::new(DMat4::IDENTITY)])];
    let size = [2400, 1400];
    let aspect = size[0] as f32 / size[1] as f32;
    let target = DVec3::new(150.0, 300.0, 0.0);
    // Distance (mm), angle off the face's normal (degrees).
    // The faces are pushed back by their slope over half an edge's width: what lies closer
    // behind them than about twice that shows (farther, or more at a glance;
    // docs/render/display.md#depth-of-lines). 7.6 m here: a pixel as large as the app's at 12.7 m
    // (its view 2334 pixels high).
    for (dist, angle) in [(7600.0, 25.0), (3000.0, 45.0), (1500.0, 60.0), (600.0, 75.0)] {
        let a = f64::to_radians(angle);
        let dir = DVec3::new(-a.sin(), -0.05, a.cos()).normalize();
        let view = glam::dcamera::rh::view::look_at_mat4(target + dir * dist, target, DVec3::Y);
        let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(35f32.to_radians(), aspect, (dist * 1e-3) as f32);
        let mut shoot = |batches: &[Batch]| {
            let frame = Frame { view, proj, batches, pixels_per_point: 2.0, ..flat_frame(&[], &[], &[], &[]) };
            draw(&mut r, &device, &queue, size, &frame)
        };
        let with = shoot(&both);
        let without = shoot(&both[..1]);
        save(&with, size, &format!("embedded_{dist}_{angle}"));
        let differ = with.chunks(4).zip(without.chunks(4)).filter(|(a, b)| a.iter().zip(b.iter()).any(|(x, y)| x.abs_diff(*y) > 8)).count();
        assert_eq!(differ, 0, "{dist} mm, {angle}°: {differ} pixels show the cup through the door");
    }
}

/// A face with a corner behind the eye is cut by the near plane: pushing that corner back must
/// not send it through the eye, where its triangles would sweep over the picture. Two blocks
/// side by side, the second mirrored, seen from close enough that one of its corners is behind
/// the eye: the first block's front face keeps one colour (docs/render/display.md#depth-of-lines).
#[test]
fn a_corner_behind_the_eye_stays_out_of_the_picture() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let (l, w, h) = (738.001753150399, 395.68428108316493, 149.1658947679753);
    let block = Solid::new_box(DVec3::ZERO, DVec3::new(l, w, h)).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 0, &[Part { id: 1, mesh: &block, face_paint: &[] }]);
    let mirrored = DMat4::from_translation(DVec3::new(2.0 * l, 0.0, 0.0)) * DMat4::from_scale(DVec3::new(-1.0, 1.0, 1.0));
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY), Placement::new(mirrored)])];
    let size = [2181, 1167];
    let eye = DVec3::new(746.4971859874138, -156.02041675682068, 224.26223019391347);
    let target = DVec3::new(674.9447150951199, 22.121949901864326, 79.0713674612081);
    let view = glam::dcamera::rh::view::look_at_mat4(eye, target, DVec3::Z);
    let near = (eye - target).length() * 1e-3;
    let proj =
        glam::camera::rh::proj::directx::perspective_infinite_reverse(35f32.to_radians(), size[0] as f32 / size[1] as f32, near as f32);
    let frame = Frame { view, proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "corner_behind_the_eye");
    let to_px = |p: DVec3| {
        let c = proj.as_dmat4() * view * p.extend(1.0);
        let n = c.truncate() / c.w;
        (((n.x + 1.0) * 0.5 * size[0] as f64).round() as u32, ((1.0 - n.y) * 0.5 * size[1] as f64).round() as u32)
    };
    // Down the first block's front face (y = 0), just under its top edge to its bottom.
    let (x, y) = to_px(DVec3::new(0.8 * l, 0.0, 0.5 * h));
    let reference = pixel(&px, size[0], x, y);
    for k in 1..20 {
        let (x, y) = to_px(DVec3::new(0.8 * l, 0.0, h * (0.5 + 0.49 * k as f64 / 20.0)));
        let c = pixel(&px, size[0], x, y);
        let off = (0..3).map(|i| c[i].abs_diff(reference[i])).max().unwrap();
        assert!(off <= 12, "front face at ({x}, {y}): {c:?}, not its colour {reference:?}");
    }
}

/// A line keeps its width up to its nearer end: two blocks side by side, the edge between them
/// running towards the eye, the second block's front face rising beside it. Its quad runs past
/// its ends along its own depth, else that end sinks into the face
/// (docs/render/display.md#depth-of-lines).
#[test]
fn an_edge_keeps_its_width_to_its_nearer_end() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let (l, w, h) = (738.0, 395.0, 149.0);
    let block = Solid::new_box(DVec3::ZERO, DVec3::new(l, w, h)).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 0, &[Part { id: 1, mesh: &block, face_paint: &[] }]);
    let second = DMat4::from_translation(DVec3::new(l, 0.0, 0.0));
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY), Placement::new(second)])];
    let size = [4362, 2334];
    let target = DVec3::new(675.0, 22.0, 79.0);
    let eye = target + DVec3::new(71.5, -178.1, 145.2).normalize() * 340.0;
    let view = glam::dcamera::rh::view::look_at_mat4(eye, target, DVec3::Z);
    let aspect = size[0] as f32 / size[1] as f32;
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(35f32.to_radians(), aspect, 0.34);
    let frame = Frame { view, proj, batches: &batches, pixels_per_point: 2.0, ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "edge_nearer_end");
    for t in [0.03, 0.06, 0.1] {
        let c = proj.as_dmat4() * view * DVec3::new(l, 0.0, h * (1.0 - t)).extend(1.0);
        let n = c.truncate() / c.w;
        let (x, y) = (((n.x + 1.0) * 0.5 * size[0] as f64).round() as i64, ((1.0 - n.y) * 0.5 * size[1] as f64).round() as u32);
        let row: Vec<f64> = (-8..=8).map(|d| pixel(&px, size[0], (x + d) as u32, y)[1] as f64).collect();
        let face = row[0].min(row[16]);
        let ink = row.iter().map(|c| (face - c).max(0.0)).sum::<f64>() / (face - 40.0);
        assert!(ink > 2.0, "{} % down the edge: {ink:.2} px of ink of its 3", t * 100.0);
    }
}

/// An axis lying on an edge is drawn over it along its whole length, and its fainter negative
/// half takes the colour of the face it covers instead of the background's
/// (docs/render/display.md#depth-of-lines).
#[test]
fn an_axis_wins_over_its_edge_and_blends_over_a_face() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let block = Solid::new_box(DVec3::ZERO, DVec3::new(738.0, 395.0, 149.0)).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 0, &[Part { id: 1, mesh: &block, face_paint: &[] }]);
    let batches = [Batch::new(1, vec![Placement::new(DMat4::IDENTITY)])];
    let size = [1600, 900];
    let target = DVec3::new(369.0, 100.0, 40.0);
    let eye = target + DVec3::new(-572.0, -1144.0, 924.0);
    let view = glam::dcamera::rh::view::look_at_mat4(eye, target, DVec3::Z);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(35f32.to_radians(), 16.0 / 9.0, 1.6);
    let red = [0.85, 0.05, 0.05];
    let line = |a: DVec3, b: DVec3, alpha: f32| Line { a, b, color: [red[0], red[1], red[2], alpha], dash: None, width: 1.5 };
    // The X axis along the block's front bottom edge, and a faint line across its top face.
    let (top_a, top_b) = (DVec3::new(100.0, 200.0, 149.0), DVec3::new(600.0, 200.0, 149.0));
    let axes = [line(DVec3::new(-20000.0, 0.0, 0.0), DVec3::new(20000.0, 0.0, 0.0), 1.0), line(top_a, top_b, 0.35)];
    let frame = Frame { view, proj, batches: &batches, axis_lines: &axes, pixels_per_point: 2.0, ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "axis_over_edge");
    let to_px = |p: DVec3| {
        let c = proj.as_dmat4() * view * p.extend(1.0);
        let n = c.truncate() / c.w;
        (((n.x + 1.0) * 0.5 * size[0] as f64).round() as i64, ((1.0 - n.y) * 0.5 * size[1] as f64).round() as i64)
    };
    let around = |(x, y): (i64, i64)| {
        let mut near = Vec::new();
        for dy in -2..=2 {
            for dx in -2..=2 {
                near.push(pixel(&px, size[0], (x + dx) as u32, (y + dy) as u32));
            }
        }
        near
    };
    for i in 1..60 {
        let p = DVec3::new(738.0 * i as f64 / 60.0, 0.0, 0.0);
        let reddest = around(to_px(p)).into_iter().max_by_key(|c| c[0] as i32 - c[1] as i32).unwrap();
        let darkest = around(to_px(p)).iter().map(|c| c[0]).min().unwrap();
        assert!(reddest[0] as i32 - reddest[1] as i32 > 120 && darkest > 100, "at {p}: {reddest:?}, red {darkest}: the edge shows");
    }
    let on_face = to_px(DVec3::new(350.0, 260.0, 149.0));
    let face = pixel(&px, size[0], on_face.0 as u32, on_face.1 as u32);
    let faint = around(to_px(top_a.lerp(top_b, 0.5))).into_iter().min_by_key(|c| c[1]).unwrap();
    assert!(faint[0] > faint[1] + 25 && faint[1] + 15 < face[1], "{faint:?} over the face {face:?}");
}

/// Every segment of a B-rep edge is a mesh edge, with its two triangles (else it would be drawn
/// where its own solid hides it): boxes, cylinders, a drilled box.
#[test]
fn brep_edges_lie_on_their_triangles() {
    use skraft_kernel::BooleanOp;
    let block = Solid::new_box(DVec3::ZERO, DVec3::new(40.0, 30.0, 18.0)).unwrap();
    let hole = Solid::new_cylinder(DVec3::new(20.0, 15.0, 5.0), 6.0, 20.0).unwrap();
    let solids =
        [block.clone(), Solid::new_cylinder(DVec3::ZERO, 17.0, 14.0).unwrap(), block.boolean(&hole, BooleanOp::Difference).unwrap()];
    for (k, solid) in solids.iter().enumerate() {
        let s = mesh_segments(&solid.mesh().unwrap(), &[]);
        assert!(!s.edges.is_empty(), "solid {k}: no edges");
        assert_eq!(s.unmatched, 0, "solid {k}: {} of {} edge segments without their triangles", s.unmatched, s.edges.len());
        let both = s.edges.iter().filter(|e| e.n1[3] != 0.0 && e.n2[3] != 0.0).count();
        assert_eq!(both, s.edges.len(), "solid {k}: edge segments with one triangle");
    }
}

/// The tables give what the sRGB curve gives, for every pair of values averaged.
#[test]
fn mip_levels_average_in_linear_light_as_the_formula() {
    let formula = |a: u8, b: u8| {
        use skraft_theme::{linear, srgb_byte};
        srgb_byte((linear(a) + linear(a) + linear(b) + linear(b)) / 4.0) as i32
    };
    for a in 0..=255u8 {
        for b in 0..=255u8 {
            let rgba = [a, a, a, 255, b, b, b, 255, a, a, a, 255, b, b, b, 255];
            let got = mip_down(&rgba, 2)[0] as i32;
            assert!((got - formula(a, b)).abs() <= 1, "{a} {b}: {got} against {}", formula(a, b));
        }
    }
    let levels = texture_levels(vec![128; (TEXTURE_SIZE * TEXTURE_SIZE * 4) as usize]);
    assert_eq!(levels.len(), TEXTURE_MIPS as usize);
    assert_eq!(levels.last().unwrap().len(), 4);
    assert_eq!(levels.last().unwrap()[0], 128, "a flat image stays as it is");
}

#[test]
fn a_body_s_texture_is_projected_in_its_part_s_axes() {
    assert_eq!(texture_axes(None, DVec3::new(5.0, 6.0, 7.0)), [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]]);
    // A body turned a quarter about z, its mesh about (10, 0, 0): its mesh's x runs along the
    // part's y, and its mesh's centre stands at (0, 10, 0).
    let turn = DMat4::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let [x, y, z] = texture_axes(Some(&turn), DVec3::new(10.0, 0.0, 0.0));
    let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(p, q)| (p - q).abs() < 1e-5);
    assert!(close(x, [0.0, 1.0, 0.0, 0.0]) && close(y, [-1.0, 0.0, 0.0, 10.0]) && close(z, [0.0, 0.0, 1.0, 0.0]), "{x:?} {y:?} {z:?}");
}

/// [`missing`] tells a device the renderer cannot draw on: WebGL2's limits (egui's on OpenGL)
/// have no storage buffers.
#[test]
fn missing_storage_buffers() {
    let webgl2 = wgpu::Limits::downlevel_webgl2_defaults();
    assert!(missing(&webgl2, wgpu::DownlevelFlags::all()).is_some());
    assert!(missing(&wgpu::Limits::default(), wgpu::DownlevelFlags::all() - wgpu::DownlevelFlags::VERTEX_STORAGE).is_some());
    assert_eq!(missing(&wgpu::Limits::default(), wgpu::DownlevelFlags::all()), None);
}

/// [`STORAGE_BUFFERS_PER_STAGE`] is what the renderer reads: it is made on a device that has
/// that many, and not on one that has one less.
#[test]
fn storage_buffers_per_stage_is_the_renderers() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let made = |storage: u32| {
        let required_limits = wgpu::Limits { max_storage_buffers_per_shader_stage: storage, ..wgpu::Limits::default() };
        let descriptor =
            wgpu::DeviceDescriptor { required_features: adapter.features() & OPTIONAL_FEATURES, required_limits, ..Default::default() };
        let (device, _queue) = pollster::block_on(adapter.request_device(&descriptor)).unwrap();
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let _renderer = Renderer::new(&device);
        pollster::block_on(scope.pop()).is_none()
    };
    assert!(made(STORAGE_BUFFERS_PER_STAGE));
    assert!(!made(STORAGE_BUFFERS_PER_STAGE - 1));
}

/// A batch drawn over: its faces alone, see-through, seen through the part around it.
#[test]
fn a_batch_over_draws_its_faces_through_everything() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let inner = Solid::new_cylinder(DVec3::new(0.0, 0.0, -8.0), 4.0, 16.0).unwrap().mesh().unwrap();
    let outer = Solid::new_box(DVec3::splat(-10.0), DVec3::splat(20.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &inner, face_paint: &[] }]);
    r.set_mesh(&device, 2, 1, &[Part { id: 2, mesh: &outer, face_paint: &[] }]);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    let red = Placement { tint: [1.0, 0.0, 0.0, 1.0], ..Placement::new(DMat4::IDENTITY) };
    let shoot = |r: &mut Renderer, over: bool| {
        let inner = Batch { over, ..Batch::new(1, vec![red]) };
        let batches = [Batch::new(2, vec![Placement::new(DMat4::IDENTITY)]), inner];
        let frame = Frame { view: front_view(), proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
        draw(r, &device, &queue, SIZE, &frame)
    };
    let reds = |px: &[u8]| px.chunks(4).filter(|p| p[0] > 200 && p[1] < 60 && p[2] < 60).count();
    let reddened = |px: &[u8]| px.chunks(4).filter(|p| p[0] as i32 > p[1] as i32 + 20 && p[0] as i32 > p[2] as i32 + 20).count();
    let hidden = shoot(&mut r, false);
    assert_eq!(reddened(&hidden), 0, "inside the box, hidden");
    let over = shoot(&mut r, true);
    save(&over, SIZE, "batch_over");
    assert_eq!(reds(&over), 0, "no line");
    assert!(reddened(&over) > 1000, "its faces over the box: {}", reddened(&over));
}

/// An occurrence is drawn while any of its box is in view: in front, across the view's edge
/// or around the eye; left out beside the view or behind the eye
/// (docs/render/display.md#in-view).
#[test]
fn a_box_off_the_view_is_left_out() {
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, 1.5, 1.0).as_dmat4();
    // The eye at the origin, looking down −Z; a 10 mm box placed at `at`.
    let seen = |at: DVec3| in_view(&(proj * DMat4::from_translation(at)), (Vec3::splat(-5.0), Vec3::splat(5.0)), [0.01, 0.01]);
    assert!(seen(DVec3::new(0.0, 0.0, -500.0)), "in front");
    assert!(seen(DVec3::ZERO), "around the eye");
    assert!(!seen(DVec3::new(0.0, 0.0, 500.0)), "behind the eye");
    assert!(!seen(DVec3::new(2000.0, 0.0, -500.0)), "beside the view");
    assert!(!seen(DVec3::new(0.0, -2000.0, -500.0)), "under the view");
    // Across the view's right edge (tan 0.4 × 1.5 × 500 ≈ 317 mm away at that depth).
    assert!(seen(DVec3::new(318.0, 0.0, -500.0)), "across the edge");
    assert!(!seen(DVec3::new(340.0, 0.0, -500.0)), "just past it");
}

/// Placements off the view are left out, and only those: the picture is the same as with all of
/// them drawn — placements across the view's edges included —, far from the origin too
/// (docs/render/display.md#in-view).
#[test]
fn placements_off_the_view_are_left_out_and_only_those() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    for offset in [DVec3::ZERO, DVec3::new(1e5, -2e5, 3e4)] {
        let cube = Solid::new_box(offset, DVec3::splat(10.0)).unwrap().mesh().unwrap();
        let eye = offset + DVec3::new(0.0, -80.0, 5.0);
        let view = glam::dcamera::rh::view::look_at_mat4(eye, offset + DVec3::new(0.0, 0.0, 5.0), DVec3::Z);
        let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
        // In view; across the left and the right edges; off to the side, behind the eye.
        let at = [(-5.0, 0.0), (-62.0, 0.0), (52.0, 0.0), (-400.0, 0.0), (0.0, -200.0)];
        let placements = at.iter().map(|(x, y)| Placement::new(DMat4::from_translation(DVec3::new(*x, *y, 0.0)))).collect();
        let batches = [Batch::new(9, placements)];
        let frame = Frame { view, proj, batches: &batches, ..flat_frame(&[], &[], &[], &[]) };
        let mut pictures = Vec::new();
        for cull in [false, true] {
            let mut r = Renderer::new(&device);
            r.cull = cull;
            r.set_mesh(&device, 9, 1, &[Part { id: 1, mesh: &cube, face_paint: &[] }]);
            pictures.push(draw(&mut r, &device, &queue, SIZE, &frame));
            assert_eq!(r.stats().culled, if cull { 2 } else { 0 }, "at {offset}: culled with culling {cull}");
        }
        save(&pictures[1], SIZE, "culled");
        // The two placements across the edges show at the picture's sides.
        assert_ne!(pixel(&pictures[1], SIZE[0], 2, SIZE[1] / 2), [255, 255, 255, 255], "at {offset}: the left one");
        assert_ne!(pixel(&pictures[1], SIZE[0], SIZE[0] - 3, SIZE[1] / 2), [255, 255, 255, 255], "at {offset}: the right one");
        assert!(pictures[0] == pictures[1], "at {offset}: the pictures differ");
    }
}

/// The still image's fingerprint follows every field the picture depends on
/// (docs/render/look.md#still-image): a placement's texture axes, a box grown.
#[test]
fn the_fingerprint_follows_textures_and_grown_boxes() {
    let batch = |to_part: Option<DMat4>| {
        let texture = to_part.map(|to_part| TextureFrame { to_part, part: 1 });
        [Batch::new(1, vec![Placement { texture, ..Placement::new(DMat4::IDENTITY) }])]
    };
    let plain = batch(None);
    let turned = batch(Some(DMat4::from_rotation_z(1.0)));
    let print = |b: &[Batch], boxes: &[BoxOutline]| fingerprint(&flat_frame(b, &[], boxes, &[]), [64, 64], 0);
    assert_ne!(print(&plain, &[]), print(&turned, &[]), "texture axes");
    let outline = BoxOutline::new(DMat4::IDENTITY, [0.0, 0.0, 0.0, 1.0], 1.0);
    let grown = BoxOutline { grow: 4.0, ..outline };
    assert_ne!(print(&plain, &[outline]), print(&plain, &[grown]), "a box grown");
}

/// With the shadows on, an edge takes its visible face's own paint, darker, over its
/// placement's colour; off, the edges' ink.
#[test]
fn edges_take_their_face_s_paint_with_the_shadows() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let cube = Solid::new_box(DVec3::splat(-5.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    let palette = [[0.8, 0.05, 0.05, 1.0], [0.05, 0.05, 0.8, 1.0]];
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &cube, face_paint: &[1; 6] }]);
    let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
    let mut inks = |shadows: bool| {
        let style = Style { palette: &palette, shadows, ..Style::default() };
        let (with, _) = shot(&mut r, &device, &queue, front_view(), p, style);
        let (without, _) = shot(&mut r, &device, &queue, front_view(), p, Style { edges: false, ..style });
        // The pixels an edge covers whole: far darker than the blue under them.
        let edges = with.chunks(4).zip(without.chunks(4)).filter(|(a, b)| b[2] > a[2].saturating_add(60) && a[0] < 60);
        edges.map(|(a, _)| (a[0], a[2])).collect::<Vec<_>>()
    };
    let lit = inks(true);
    assert!(lit.len() > 50, "{} edge pixels", lit.len());
    let blue = lit.iter().filter(|(red, blue)| *blue > red + 30).count();
    assert!(blue * 10 > lit.len() * 9, "{blue} blue pixels of {}", lit.len());
    let plain = inks(false);
    assert!(plain.iter().any(|(red, blue)| *blue < red + 30), "the ink stays without the shadows");
}

/// A block over a slab casts its shadow on it, away from the sun; none without the option, and
/// none from what the section cuts away.
#[test]
fn a_block_casts_its_shadow() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    let slab = Solid::new_box(DVec3::new(-50.0, -50.0, -5.0), DVec3::new(100.0, 100.0, 5.0)).unwrap().mesh().unwrap();
    let block = Solid::new_box(DVec3::new(-5.0, -5.0, 20.0), DVec3::splat(10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &slab, face_paint: &[] }]);
    r.set_mesh(&device, 2, 1, &[Part { id: 2, mesh: &block, face_paint: &[] }]);
    let batches = [1, 2].map(|k| Batch::new(k, vec![Placement::new(DMat4::IDENTITY)]));
    // Straight from above.
    let view = DMat4::from_translation(DVec3::new(0.0, 0.0, -100.0));
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(0.8, SIZE[0] as f32 / SIZE[1] as f32, 1.0);
    // The shadow of the block's middle on the slab, and the point as far on the sun's side.
    let sun = crate::shadow::SUN;
    let at = -sun * (25.0 / sun.z);
    let mut seen = |shadows: bool, section: Option<Section>| {
        let style = Style { shadows, section, ..Style::default() };
        let px = draw(&mut r, &device, &queue, SIZE, &Frame::new(view, proj, [1.0; 3], style, &batches, 1.0));
        [at, -at].map(|p| {
            let c = proj * view.transform_point3(DVec3::new(p.x, p.y, 0.0)).as_vec3().extend(1.0);
            let q = [(0.5 + 0.5 * c.x / c.w) * SIZE[0] as f32, (0.5 - 0.5 * c.y / c.w) * SIZE[1] as f32];
            pixel(&px, SIZE[0], q[0] as u32, q[1] as u32)[1]
        })
    };
    let [shade, light] = seen(true, None);
    assert!(light > shade + 60, "in the shadow {shade}, in the light {light}");
    let [a, b] = seen(false, None);
    assert!(a.abs_diff(b) < 10, "no shadow without the option: {a}, {b}");
    let [a, b] = seen(true, Some(Section { origin: DVec3::new(0.0, 0.0, 10.0), normal: DVec3::Z }));
    assert!(a.abs_diff(b) < 10, "no shadow from what is cut away: {a}, {b}");
}

/// Where a material shows its core (docs/render/look.md#cores), in colours: a sheet's face is
/// its own, its edges and the bottom of its groove the core's; solid wood's end is, its long
/// edge not.
#[test]
fn a_core_shows_where_the_material_is_cut() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // Is the middle of the view, looking at `target` along `dir`, green (the core's)?
    let mut core_at = |place: f32, size: DVec3, target: DVec3, dir: DVec3| {
        let mut r = Renderer::new(&device);
        let slab = Solid::new_box(-size / 2.0, size).unwrap().mesh().unwrap();
        r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &slab, face_paint: &[] }]);
        let up = if dir.z.abs() > 0.5 { DVec3::Y } else { DVec3::Z };
        let view = glam::dcamera::rh::view::look_at_mat4(target - dir * 30.0, target, up);
        let palette = [[0.8, 0.05, 0.05, 1.0]];
        let cores = [[NO_TEXTURE, [0.05, 0.8, 0.05, place], [1.0, 1.0, 1.0, 0.0]]];
        let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
        let (px, _) = shot(&mut r, &device, &queue, view, p, Style { palette: &palette, cores: &cores, ..Style::default() });
        let c = pixel(&px, SIZE[0], SIZE[0] / 2, SIZE[1] / 2);
        assert!(c[0].abs_diff(c[1]) > 60, "neither: {c:?}");
        c[1] > c[0]
    };
    let slab = DVec3::new(40.0, 30.0, 10.0);
    let (top, side, end) = (DVec3::Z * 5.0, DVec3::Y * -15.0, DVec3::X * 20.0);
    let at = |place, core_at: &mut dyn FnMut(f32, DVec3, DVec3, DVec3) -> bool| {
        [core_at(place, slab, top, DVec3::NEG_Z), core_at(place, slab, side, DVec3::Y), core_at(place, slab, end, DVec3::NEG_X)]
    };
    assert_eq!(at(CORE_SHEET, &mut core_at), [false, true, true], "a sheet");
    assert_eq!(at(CORE_END_GRAIN, &mut core_at), [false, false, true], "solid wood");
    assert_eq!(at(0.0, &mut core_at), [false; 3], "no core");
}

/// A flat sheet's outer planes, none for a bent one: a core shows but on them.
#[test]
fn only_a_flat_sheet_has_outer_planes_for_its_core() {
    let v =
        |x: f32, z: f32| [Vertex { pos: [x, 0.0, z], normal: [0.0; 3], paint: 0 }, Vertex { pos: [x, 9.0, z], normal: [0.0; 3], paint: 0 }];
    let strip = |points: &[(f32, f32)]| {
        let vertices: Vec<Vertex> = points.iter().flat_map(|(x, z)| v(*x, *z)).collect();
        let quads = (0..points.len() as u32 - 1).flat_map(|k| [2 * k, 2 * k + 1, 2 * k + 2, 2 * k + 1, 2 * k + 3, 2 * k + 2]);
        outer_planes(&vertices, &quads.collect::<Vec<u32>>(), (Vec3::new(-9.0, 0.0, -2.0), Vec3::new(9.0, 9.0, 2.0)))
    };
    assert_eq!(strip(&[(-9.0, -2.0), (9.0, -2.0), (9.0, 2.0), (-9.0, 2.0)]), [-2.0, 2.0]);
    let arc: Vec<(f32, f32)> =
        (0..=20).map(|k| (k as f32 / 20.0 * std::f32::consts::PI).sin_cos()).map(|(s, c)| (9.0 * c, 4.0 * s - 2.0)).collect();
    assert_eq!(strip(&arc), [0.0; 2]);
}

/// A groove's bottom shows its core's colour, or its image when it is alike in every direction
/// (docs/render/look.md#cores); an edge its image either way.
#[test]
fn a_uniform_core_shows_its_image_on_a_groove_s_bottom() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let mut r = Renderer::new(&device);
    // A sheet 10 thick, half of its top 4 lower: a rebate, its bottom at 1.
    let low = Solid::new_box(DVec3::new(-20.0, -15.0, -5.0), DVec3::new(20.0, 30.0, 6.0)).unwrap().mesh().unwrap();
    let high = Solid::new_box(DVec3::new(0.0, -15.0, -5.0), DVec3::new(20.0, 30.0, 10.0)).unwrap().mesh().unwrap();
    r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &low, face_paint: &[] }, Part { id: 2, mesh: &high, face_paint: &[] }]);
    // The image blue, the core's colour green.
    let blue: Vec<u8> = [10, 10, 230, 255].repeat((TEXTURE_SIZE * TEXTURE_SIZE) as usize);
    let levels = texture_levels(blue);
    r.set_textures(&device, &queue, &[(7, levels.as_slice())]);
    let palette = [[0.8, 0.05, 0.05, 1.0]];
    let mut seen = |uniform: f32, target: DVec3, dir: DVec3| {
        let up = if dir.z.abs() > 0.5 { DVec3::Y } else { DVec3::Z };
        let view = glam::dcamera::rh::view::look_at_mat4(target - dir * 30.0, target, up);
        let cores = [[texture_entry(0, [10.0, 10.0], 0.0), [0.05, 0.8, 0.05, CORE_SHEET], [1.0, 1.0, 1.0, uniform]]];
        let p = Placement { material: 0, ..Placement::new(DMat4::IDENTITY) };
        let (px, _) = shot(&mut r, &device, &queue, view, p, Style { palette: &palette, cores: &cores, ..Style::default() });
        let c = pixel(&px, SIZE[0], SIZE[0] / 2, SIZE[1] / 2);
        ["red", "green", "blue"][(0..3).max_by_key(|k| c[*k]).unwrap()]
    };
    let (bottom, top, edge) = (DVec3::new(-10.0, 0.0, 1.0), DVec3::new(10.0, 0.0, 5.0), DVec3::new(10.0, -15.0, 0.0));
    for (uniform, at_bottom) in [(0.0, "green"), (1.0, "blue")] {
        assert_eq!(seen(uniform, bottom, DVec3::NEG_Z), at_bottom, "bottom, {uniform}");
        assert_eq!(seen(uniform, top, DVec3::NEG_Z), "red", "top, {uniform}");
        assert_eq!(seen(uniform, edge, DVec3::Y), "blue", "edge, {uniform}");
    }
}

/// A bent sheet shows its core on its cuts, never on its two skins, in the colour of each face
/// (docs/render/look.md#cores).
#[test]
fn a_bent_sheet_shows_its_core_on_its_cuts() {
    use skraft_kernel::profile::{Corner, bulge_of};
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    // A quarter of a ring, 40 to 50 from the axis, 60 high, bent about Z.
    let at = |r: f64, a: f64| DVec2::from_angle(a) * r;
    let quarter = std::f64::consts::FRAC_PI_2;
    let profile = [
        Corner::arc(at(50.0, 0.0), bulge_of(quarter)),
        Corner::new(at(50.0, quarter)),
        Corner::arc(at(40.0, quarter), -bulge_of(quarter)),
        Corner::new(at(40.0, 0.0)),
    ];
    let mesh = Solid::new_prism(DVec3::ZERO, &profile, 60.0).unwrap().mesh().unwrap();
    let palette = [[0.8, 0.05, 0.05, 1.0]];
    let cores = [[NO_TEXTURE, [0.05, 0.8, 0.05, CORE_SHEET], [1.0, 1.0, 1.0, 0.0]]];
    let out = at(1.0, quarter / 2.0).extend(0.0);
    // Painted by its material, then face by face.
    for (material, face_paint) in [(0, &[][..]), (NO_MATERIAL, &[0; 6][..])] {
        let mut r = Renderer::new(&device);
        r.set_mesh(&device, 1, 1, &[Part { id: 1, mesh: &mesh, face_paint }]);
        let mut seen = |target: DVec3, dir: DVec3| {
            let up = if dir.z.abs() > 0.5 { DVec3::Y } else { DVec3::Z };
            let view = glam::dcamera::rh::view::look_at_mat4(target - dir * 20.0, target, up);
            let p = Placement { material, ..Placement::new(DMat4::IDENTITY) };
            let (px, _) = shot(&mut r, &device, &queue, view, p, Style { palette: &palette, cores: &cores, ..Style::default() });
            let c = pixel(&px, SIZE[0], SIZE[0] / 2, SIZE[1] / 2);
            ["red", "green", "blue"][(0..3).max_by_key(|k| c[*k]).unwrap()]
        };
        let z = DVec3::Z * 30.0;
        assert_eq!(seen(out * 50.0 + z, -out), "red", "outside");
        assert_eq!(seen(out * 40.0 + z, out), "red", "inside");
        assert_eq!(seen(out * 45.0 + DVec3::Z * 60.0, DVec3::NEG_Z), "green", "top");
        assert_eq!(seen(DVec3::new(45.0, 0.0, 30.0), DVec3::Y), "green", "end");
    }
}

/// A long part seen from close to it, its ends far ahead of the eye and behind it: the end of a
/// batten against its rib, flush with its top, does not come through that top (issue #87,
/// docs/render/display.md#depth-of-lines).
#[test]
fn a_long_face_hides_the_end_against_it() {
    let Some((device, queue)) = device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let rib = Solid::new_box(DVec3::new(-359.2346, 35.0, 45.0), DVec3::new(2000.0, 10.0, 10.0)).unwrap().mesh().unwrap();
    let batten = Solid::new_box(DVec3::new(876.9193, 45.0, 45.0), DVec3::new(114.0, 795.0, 10.0)).unwrap().mesh().unwrap();
    let mut r = Renderer::new(&device);
    r.set_mesh(&device, 1, 0, &[Part { id: 1, mesh: &rib, face_paint: &[] }]);
    r.set_mesh(&device, 2, 0, &[Part { id: 2, mesh: &batten, face_paint: &[] }]);
    let of = |material| Placement { material, ..Placement::new(DMat4::IDENTITY) };
    let batches = [Batch::new(1, vec![of(0)]), Batch::new(2, vec![of(1)])];
    let palette = [[0.1, 0.1, 0.9, 1.0], [0.9, 0.1, 0.1, 1.0]];
    let size = [2560, 1630];
    let eye = DVec3::new(1025.453823850587, 23.447941141989713, 65.99093112436503);
    let (yaw, pitch) = (2.540994746540009f64, -0.27275981120945003f64);
    let dir = DVec3::new(pitch.cos() * yaw.cos(), pitch.cos() * yaw.sin(), pitch.sin());
    let view = glam::dcamera::rh::view::look_at_mat4(eye, eye + dir, DVec3::Z);
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(35f32.to_radians(), size[0] as f32 / size[1] as f32, 0.04);
    let style = Style { palette: &palette, textures: &[NO_TEXTURE, NO_TEXTURE], ..Style::default() };
    let frame = Frame { view, proj, style, batches: &batches, pixels_per_point: 2.0, ..flat_frame(&[], &[], &[], &[]) };
    let px = draw(&mut r, &device, &queue, size, &frame);
    save(&px, size, "long_face");
    // Straight down the picture from the edge between them: how many pixels of the batten.
    let (mut worst, mut seen) = (0, 0);
    for x in [900.0, 920.0, 940.0, 960.0, 975.0, 985.0] {
        let [u, v] = on_picture(proj * view.as_mat4(), size, DVec3::new(x, 45.0, 55.0));
        if !(0.0..size[0] as f64).contains(&u) || !(0.0..size[1] as f64 - 60.0).contains(&v) {
            continue;
        }
        let red = (3..60)
            .filter(|d| {
                let c = pixel(&px, size[0], u as u32, v as u32 + d);
                c[0] > c[2]
            })
            .count();
        worst = worst.max(red);
        seen += 1;
    }
    assert!(seen >= 4, "only {seen} points of the edge in the picture");
    assert!(worst <= 1, "{worst} px of the batten show through the rib's top");
}
