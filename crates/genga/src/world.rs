use crate::canvas::Canvas;
use crate::math::{Random, V2, V3, lerp, saturate, v2, v3};
use crate::solid::{Body, CelLight, march};
use rayon::prelude::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path as FilePath;

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: V3,
    pub right: V3,
    pub up: V3,
    pub forward: V3,
    /// Distance to the picture plane, measured in picture heights.
    pub focal: f32,
}

impl Camera {
    pub fn looking(eye: V3, target: V3, vertical_angle: f32, roll: f32) -> Camera {
        let forward = (target - eye).normalized();
        let right = V3::UP.cross(forward).normalized();
        let up = forward.cross(right);
        let (s, c) = roll.to_radians().sin_cos();
        Camera {
            eye,
            right: right * c + up * s,
            up: up * c - right * s,
            forward,
            focal: 0.5 / (vertical_angle.to_radians() * 0.5).tan(),
        }
    }

    /// Returns the picture position in pixels and the depth along the view axis.
    pub fn project(&self, p: V3, width: usize, height: usize) -> (V2, f32) {
        let d = p - self.eye;
        let depth = d.dot(self.forward);
        let scale = self.focal * height as f32 / depth.max(1e-4);
        (
            v2(width as f32 * 0.5 + d.dot(self.right) * scale, height as f32 * 0.5 - d.dot(self.up) * scale),
            depth,
        )
    }

    /// Pixels per world unit at the given depth.
    pub fn scale_at(&self, depth: f32, height: usize) -> f32 {
        self.focal * height as f32 / depth
    }

    /// A view ray whose component along the view axis is one, so its parameter is the depth.
    #[inline(always)]
    pub fn ray(&self, x: f32, y: f32, width: usize, height: usize) -> V3 {
        let scale = 1.0 / (self.focal * height as f32);
        self.forward
            + self.right * ((x - width as f32 * 0.5) * scale)
            - self.up * ((y - height as f32 * 0.5) * scale)
    }

    /// The camera as seen in a flat mirror.
    pub fn mirrored(&self, point: V3, normal: V3) -> Camera {
        let flip = |d: V3| d - normal * (2.0 * d.dot(normal));
        Camera {
            eye: point + flip(self.eye - point),
            right: flip(self.right),
            up: flip(self.up),
            forward: flip(self.forward),
            focal: self.focal,
        }
    }
}

/// The place on a surface that a pattern is asked to colour.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub position: V3,
    pub normal: V3,
    /// Position on the panel in world units, from its first corner.
    pub along: V2,
    /// Size of the panel in world units.
    pub size: V2,
    pub view: V3,
    pub depth: f32,
}

type Pattern = Box<dyn Fn(&Spot) -> V3 + Send + Sync>;

pub struct Material {
    pub albedo: V3,
    pub glow: V3,
    pub opacity: f32,
    /// Mirror strength when seen straight on. It grows at flat angles.
    pub polish: f32,
    pub line: f32,
    pattern: Option<Pattern>,
    glow_pattern: Option<Pattern>,
}

impl Material {
    pub fn new(albedo: V3) -> Material {
        Material { albedo, glow: V3::ZERO, opacity: 1.0, polish: 0.0, line: 0.5, pattern: None, glow_pattern: None }
    }
    pub fn glowing(color: V3) -> Material {
        Material { glow: color, line: 0.0, ..Material::new(V3::ZERO) }
    }
    pub fn polished(mut self, strength: f32) -> Material {
        self.polish = strength;
        self
    }
    pub fn lines(mut self, strength: f32) -> Material {
        self.line = strength;
        self
    }
    pub fn clear(mut self, opacity: f32) -> Material {
        self.opacity = opacity;
        self
    }
    /// Colours the surface. The result replaces the albedo.
    pub fn pattern(mut self, pattern: impl Fn(&Spot) -> V3 + Send + Sync + 'static) -> Material {
        self.pattern = Some(Box::new(pattern));
        self
    }
    /// Adds light that does not take part in baking, such as lit windows or painted reflections.
    pub fn glow_pattern(mut self, pattern: impl Fn(&Spot) -> V3 + Send + Sync + 'static) -> Material {
        self.glow_pattern = Some(Box::new(pattern));
        self
    }
    fn albedo_at(&self, spot: &Spot) -> V3 {
        self.pattern.as_ref().map_or(self.albedo, |pattern| pattern(spot))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MaterialId(usize);

struct Panel {
    origin: V3,
    u: V3,
    v: V3,
    normal: V3,
    plane: f32,
    /// Rows of the inverse of the panel's axes, to find the panel position of a world point.
    inverse_u: V3,
    inverse_v: V3,
    size: V2,
    material: MaterialId,
    fixed: bool,
    light_width: usize,
    light_height: usize,
    light: Vec<V3>,
}

impl Panel {
    #[inline(always)]
    fn locate(&self, p: V3) -> (f32, f32) {
        let d = p - self.origin;
        (d.dot(self.inverse_u), d.dot(self.inverse_v))
    }

    fn light_at(&self, u: f32, v: f32) -> V3 {
        if self.light.is_empty() {
            return V3::splat(1.0);
        }
        let x = u * self.light_width as f32 - 0.5;
        let y = v * self.light_height as f32 - 0.5;
        let (xf, yf) = (x.floor(), y.floor());
        let clamp = |i: f32, size: usize| (i.max(0.0) as usize).min(size - 1);
        let (x0, x1) = (clamp(xf, self.light_width), clamp(xf + 1.0, self.light_width));
        let (y0, y1) = (clamp(yf, self.light_height), clamp(yf + 1.0, self.light_height));
        let row = |y: usize| {
            self.light[y * self.light_width + x0].lerp(self.light[y * self.light_width + x1], x - xf)
        };
        row(y0).lerp(row(y1), y - yf)
    }
}

struct Branch {
    low: V3,
    high: V3,
    /// Leaf: first entry in `order`. Inner node: index of the second child.
    link: u32,
    count: u32,
}

/// A soft dark area that a body casts on the set around it.
#[derive(Clone, Copy, Debug)]
pub struct Occluder {
    pub center: V3,
    pub radius: f32,
}

pub struct Haze {
    pub color: V3,
    /// Distance at which about two thirds of the light is lost.
    pub distance: f32,
    pub start: f32,
}

/// A flat surface that reflects the set.
pub struct Mirror {
    pub point: V3,
    pub normal: V3,
    pub blur: f32,
}

type Sky = Box<dyn Fn(V3) -> V3 + Send + Sync>;

/// A set built from flat panels, lit once by path tracing.
pub struct World {
    materials: Vec<Material>,
    panels: Vec<Panel>,
    branches: Vec<Branch>,
    order: Vec<u32>,
    pub sky: Sky,
    pub haze: Option<Haze>,
    pub mirrors: Vec<Mirror>,
}

#[derive(Clone, Copy)]
struct Contact {
    distance: f32,
    panel: u32,
    u: f32,
    v: f32,
}

impl World {
    pub fn new(sky: impl Fn(V3) -> V3 + Send + Sync + 'static) -> World {
        World {
            materials: Vec::new(),
            panels: Vec::new(),
            branches: Vec::new(),
            order: Vec::new(),
            sky: Box::new(sky),
            haze: None,
            mirrors: Vec::new(),
        }
    }

    pub fn material(&mut self, material: Material) -> MaterialId {
        self.materials.push(material);
        MaterialId(self.materials.len() - 1)
    }

    fn push(&mut self, origin: V3, u: V3, v: V3, material: MaterialId, fixed: bool) {
        let cross = u.cross(v);
        let normal = cross.normalized();
        let area = cross.dot(cross).max(1e-12);
        self.panels.push(Panel {
            origin,
            u,
            v,
            normal,
            plane: normal.dot(origin),
            inverse_u: v.cross(cross) / area,
            inverse_v: cross.cross(u) / area,
            size: v2(u.length(), v.length()),
            material,
            fixed,
            light_width: 0,
            light_height: 0,
            light: Vec::new(),
        });
    }

    /// A flat panel. Its front side is `u × v`.
    pub fn panel(&mut self, origin: V3, u: V3, v: V3, material: MaterialId) {
        self.push(origin, u, v, material, true);
    }

    /// A panel that moves during the shot. It takes no part in baking.
    pub fn moving_panel(&mut self, origin: V3, u: V3, v: V3, material: MaterialId) {
        self.push(origin, u, v, material, false);
    }

    pub fn block(&mut self, low: V3, high: V3, material: MaterialId) {
        let size = high - low;
        self.slanted_block(low, v3(size.x, 0.0, 0.0), v3(0.0, size.y, 0.0), v3(0.0, 0.0, size.z), material, true);
    }

    pub fn moving_block(&mut self, origin: V3, x: V3, y: V3, z: V3, material: MaterialId) {
        self.slanted_block(origin, x, y, z, material, false);
    }

    fn slanted_block(&mut self, o: V3, x: V3, y: V3, z: V3, material: MaterialId, fixed: bool) {
        self.push(o, y, x, material, fixed);
        self.push(o + z, x, y, material, fixed);
        self.push(o, z, y, material, fixed);
        self.push(o + x, y, z, material, fixed);
        self.push(o + y, z, x, material, fixed);
        self.push(o, x, z, material, fixed);
    }

    /// An upright round column made of flat strips.
    pub fn column(&mut self, base: V3, radius: f32, height: f32, sides: usize, material: MaterialId) {
        let corner = |i: usize| {
            let (s, c) = (i as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
            base + v3(c * radius, 0.0, s * radius)
        };
        for i in 0..sides {
            let (a, b) = (corner(i), corner(i + 1));
            self.push(a, v3(0.0, height, 0.0), b - a, material, true);
        }
    }

    fn build_tree(&mut self) {
        self.order = (0..self.panels.len() as u32).filter(|i| self.panels[*i as usize].fixed).collect();
        self.branches.clear();
        let mut order = std::mem::take(&mut self.order);
        let count = order.len();
        self.split(&mut order, 0, count);
        self.order = order;
    }

    fn split(&mut self, order: &mut [u32], start: usize, count: usize) -> usize {
        let (mut low, mut high) = (V3::splat(f32::MAX), V3::splat(f32::MIN));
        for index in &order[start..start + count] {
            let panel = &self.panels[*index as usize];
            for corner in [panel.origin, panel.origin + panel.u, panel.origin + panel.v, panel.origin + panel.u + panel.v] {
                low = low.min(corner);
                high = high.max(corner);
            }
        }
        let node = self.branches.len();
        let margin = V3::splat(1e-3);
        self.branches.push(Branch { low: low - margin, high: high + margin, link: start as u32, count: count as u32 });
        if count > 3 {
            let size = high - low;
            let axis = if size.x > size.y && size.x > size.z { 0 } else if size.y > size.z { 1 } else { 2 };
            let key = |index: &u32| {
                let panel = &self.panels[*index as usize];
                let center = panel.origin + (panel.u + panel.v) * 0.5;
                [center.x, center.y, center.z][axis]
            };
            order[start..start + count].sort_by(|a, b| key(a).total_cmp(&key(b)));
            let half = count / 2;
            self.split(order, start, half);
            let second = self.split(order, start + half, count - half);
            self.branches[node].link = second as u32;
            self.branches[node].count = 0;
        }
        node
    }

    fn trace(&self, origin: V3, direction: V3, limit: f32) -> Option<Contact> {
        if self.branches.is_empty() {
            return None;
        }
        let inverse = v3(1.0 / direction.x, 1.0 / direction.y, 1.0 / direction.z);
        let mut best: Option<Contact> = None;
        let mut reach = limit;
        let mut stack = [0u32; 48];
        let mut depth = 1;
        while depth > 0 {
            depth -= 1;
            let index = stack[depth] as usize;
            let branch = &self.branches[index];
            let (a, b) = ((branch.low - origin) * inverse, (branch.high - origin) * inverse);
            let (near, far) = (a.min(b), a.max(b));
            let enter = near.x.max(near.y).max(near.z).max(0.0);
            if enter > far.x.min(far.y).min(far.z).min(reach) {
                continue;
            }
            if branch.count == 0 {
                stack[depth] = branch.link;
                stack[depth + 1] = index as u32 + 1;
                depth += 2;
                continue;
            }
            for slot in branch.link..branch.link + branch.count {
                let id = self.order[slot as usize];
                let panel = &self.panels[id as usize];
                let facing = panel.normal.dot(direction);
                if facing.abs() < 1e-7 {
                    continue;
                }
                let distance = (panel.plane - panel.normal.dot(origin)) / facing;
                if distance <= 1e-4 || distance >= reach {
                    continue;
                }
                let (u, v) = panel.locate(origin + direction * distance);
                if (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v) {
                    reach = distance;
                    best = Some(Contact { distance, panel: id, u, v });
                }
            }
        }
        best
    }

    fn incoming(&self, mut origin: V3, mut direction: V3, bounces: u32, random: &mut Random) -> V3 {
        let mut carried = V3::splat(1.0);
        let mut light = V3::ZERO;
        for _ in 0..bounces {
            let Some(contact) = self.trace(origin, direction, 1e6) else {
                return light + carried * (self.sky)(direction);
            };
            let panel = &self.panels[contact.panel as usize];
            let material = &self.materials[panel.material.0];
            let position = origin + direction * contact.distance;
            let normal = if panel.normal.dot(direction) > 0.0 { -panel.normal } else { panel.normal };
            light += carried * material.glow;
            if material.opacity < 1.0 {
                origin = position + direction * 1e-3;
                continue;
            }
            carried = carried
                * material.albedo_at(&Spot {
                    position,
                    normal,
                    along: v2(contact.u * panel.size.x, contact.v * panel.size.y),
                    size: panel.size,
                    view: direction,
                    depth: contact.distance,
                });
            origin = position + normal * 1e-3;
            direction = scattered(normal, random.next(), random.next());
        }
        light
    }

    fn geometry_key(&self, detail: f32, samples: usize) -> u64 {
        let mut hasher = DefaultHasher::new();
        let mut add = |v: V3| [v.x, v.y, v.z].map(f32::to_bits).hash(&mut hasher);
        add(v3(detail, samples as f32, self.panels.len() as f32));
        for direction in [v3(0.0, 1.0, 0.0), v3(0.0, 0.1, 1.0), v3(1.0, 0.2, 0.0), v3(-1.0, -0.1, 0.0), v3(0.0, 0.3, -1.0)] {
            add((self.sky)(direction.normalized()));
        }
        for panel in self.panels.iter().filter(|p| p.fixed) {
            add(panel.origin);
            add(panel.u);
            add(panel.v);
            let material = &self.materials[panel.material.0];
            add(material.albedo);
            add(material.glow);
            add(v3(material.opacity, 0.0, 0.0));
        }
        hasher.finish()
    }

    /// Computes how much light reaches every part of the set. Results are reused while the set does not change.
    pub fn bake(&mut self, detail: f32, samples: usize, cache: &FilePath) -> std::io::Result<()> {
        self.build_tree();
        let key = self.geometry_key(detail, samples);
        let file = cache.join(format!("light-{key:016x}.bin"));
        for panel in &mut self.panels {
            let cells = |size: f32| ((size * detail).ceil() as usize).clamp(2, 160);
            if panel.fixed {
                panel.light_width = cells(panel.size.x);
                panel.light_height = cells(panel.size.y);
            }
        }
        if let Ok(bytes) = std::fs::read(&file) {
            let mut values = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            for panel in self.panels.iter_mut().filter(|p| p.fixed) {
                let cells = panel.light_width * panel.light_height;
                let light: Vec<V3> = (0..cells)
                    .map_while(|_| Some(v3(values.next()?, values.next()?, values.next()?)))
                    .collect();
                if light.len() != cells {
                    return Err(std::io::Error::other(format!("the light cache {} is too short", file.display())));
                }
                panel.light = light;
            }
            return Ok(());
        }
        let baked: Vec<Vec<V3>> = self
            .panels
            .par_iter()
            .enumerate()
            .map(|(index, panel)| if panel.fixed { self.bake_panel(index, panel, samples) } else { Vec::new() })
            .collect();
        let mut bytes = Vec::new();
        for (panel, light) in self.panels.iter_mut().zip(baked) {
            for value in light.iter().flat_map(|l| [l.x, l.y, l.z]) {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            panel.light = light;
        }
        std::fs::create_dir_all(cache)?;
        std::fs::write(&file, bytes)
    }

    fn bake_panel(&self, index: usize, panel: &Panel, samples: usize) -> Vec<V3> {
        let (width, height) = (panel.light_width, panel.light_height);
        let side = (samples as f32).sqrt().ceil() as usize;
        let raw: Vec<V3> = (0..width * height)
            .into_par_iter()
            .map(|cell| {
                let mut random = Random::new((index * 1_000_003 + cell) as u32);
                let mut sum = V3::ZERO;
                for i in 0..side * side {
                    let u = ((cell % width) as f32 + random.next()) / width as f32;
                    let v = ((cell / width) as f32 + random.next()) / height as f32;
                    let origin = panel.origin + panel.u * u + panel.v * v + panel.normal * 1e-3;
                    let a = ((i % side) as f32 + random.next()) / side as f32;
                    let b = ((i / side) as f32 + random.next()) / side as f32;
                    let light = self.incoming(origin, scattered(panel.normal, a, b), 5, &mut random);
                    sum += light.min(V3::splat(12.0));
                }
                sum / (side * side) as f32
            })
            .collect();
        smoothed(&raw, width, height)
    }

    /// Draws the set and the bodies in it. `width` and `height` are the final picture size.
    pub fn shoot(&self, camera: &Camera, scene: &Staging, width: usize, height: usize) -> Take {
        let reflections: Vec<Canvas> = self
            .mirrors
            .iter()
            .map(|mirror| {
                let plate = self.expose(&camera.mirrored(mirror.point, mirror.normal), scene, width, height, Some(mirror), &[]);
                plate.develop(1).canvas.blurred(mirror.blur * height as f32 / 1080.0)
            })
            .collect();
        self.expose(camera, scene, width * 2, height * 2, None, &reflections).develop(2)
    }

    fn expose(
        &self,
        camera: &Camera,
        scene: &Staging,
        width: usize,
        height: usize,
        behind: Option<&Mirror>,
        reflections: &[Canvas],
    ) -> Plate {
        let mut plate = Plate::new(width, height);
        let outlines: Vec<Option<Vec<V2>>> =
            self.panels.iter().map(|panel| visible_outline(panel, camera, width, height)).collect();
        const BAND: usize = 24;
        plate.bands(BAND).for_each(|(band, color, depth, surface)| {
            let first_row = band * BAND;
            for (index, outline) in outlines.iter().enumerate() {
                let panel = &self.panels[index];
                if self.materials[panel.material.0].opacity < 1.0 {
                    continue;
                }
                if let Some(outline) = outline {
                    fill_depth(panel, index as u32, outline, camera, behind, width, height, first_row, depth, surface);
                }
            }
            for (row, ((color, depth), surface)) in
                color.chunks_mut(width).zip(depth.chunks_mut(width)).zip(surface.chunks_mut(width)).enumerate()
            {
                let y = (first_row + row) as f32 + 0.5;
                for x in 0..width {
                    let ray = camera.ray(x as f32 + 0.5, y, width, height);
                    if surface[x] == NOTHING {
                        color[x] = self.hazed((self.sky)(ray.normalized()), 1e6);
                        continue;
                    }
                    let screen = v2((x as f32 + 0.5) / width as f32, y / height as f32);
                    let panel = &self.panels[(surface[x] - 1) as usize];
                    color[x] = self.lit(panel, camera.eye + ray * depth[x], ray, depth[x], scene, behind, screen, reflections);
                }
            }
        });
        for body in &scene.bodies {
            march(*body, camera, &scene.light, behind.map(|m| (m.point, m.normal)), &mut plate);
        }
        plate.ink_edges(&|surface| self.line_of(surface), &scene.light, camera.focal);
        self.add_clear_panels(&mut plate, camera, scene, &outlines, behind, reflections);
        plate
    }

    fn line_of(&self, surface: u32) -> (V3, f32) {
        let panel = &self.panels[(surface - 1) as usize];
        (panel.normal, self.materials[panel.material.0].line)
    }

    fn add_clear_panels(
        &self,
        plate: &mut Plate,
        camera: &Camera,
        scene: &Staging,
        outlines: &[Option<Vec<V2>>],
        behind: Option<&Mirror>,
        reflections: &[Canvas],
    ) {
        let mut clear: Vec<(usize, f32)> = (0..self.panels.len())
            .filter(|i| self.materials[self.panels[*i].material.0].opacity < 1.0 && outlines[*i].is_some())
            .map(|i| {
                let panel = &self.panels[i];
                (i, (panel.origin + (panel.u + panel.v) * 0.5 - camera.eye).dot(camera.forward))
            })
            .collect();
        clear.sort_by(|a, b| b.1.total_cmp(&a.1));
        let (width, height) = (plate.width, plate.height);
        for (index, _) in clear {
            let panel = &self.panels[index];
            let opacity = self.materials[panel.material.0].opacity;
            let Some(outline) = &outlines[index] else { continue };
            plate.bands(1).for_each(|(row, color, depth, _)| {
                let Some((from, to)) = span(outline, row as f32 + 0.5, width) else { return };
                let y = row as f32 + 0.5;
                for x in from..to {
                    let ray = camera.ray(x as f32 + 0.5, y, width, height);
                    let distance = (panel.plane - panel.normal.dot(camera.eye)) / panel.normal.dot(ray);
                    if distance <= 0.0 || distance >= depth[x] {
                        continue;
                    }
                    let screen = v2((x as f32 + 0.5) / width as f32, y / height as f32);
                    let lit = self.lit(panel, camera.eye + ray * distance, ray, distance, scene, behind, screen, reflections);
                    color[x] = color[x] * (1.0 - opacity) + lit;
                }
            });
        }
    }

    #[inline(always)]
    fn hazed(&self, color: V3, depth: f32) -> V3 {
        match &self.haze {
            Some(haze) if depth < 1e5 => {
                color.lerp(haze.color, 1.0 - (-(depth - haze.start).max(0.0) / haze.distance).exp())
            }
            _ => color,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lit(
        &self,
        panel: &Panel,
        position: V3,
        ray: V3,
        depth: f32,
        scene: &Staging,
        behind: Option<&Mirror>,
        screen: V2,
        reflections: &[Canvas],
    ) -> V3 {
        let material = &self.materials[panel.material.0];
        let (u, v) = panel.locate(position);
        let view = ray.normalized();
        let normal = if panel.normal.dot(ray) > 0.0 { -panel.normal } else { panel.normal };
        let spot = Spot { position, normal, along: v2(u * panel.size.x, v * panel.size.y), size: panel.size, view, depth };
        let mut light = if panel.fixed { panel.light_at(u, v) } else { scene.moving_light };
        for occluder in &scene.occluders {
            let away = occluder.center - position;
            let distance = away.length().max(occluder.radius);
            let share = occluder.radius / distance;
            light *= 1.0 - saturate(normal.dot(away) / distance * share * share);
        }
        let share = if material.opacity < 1.0 { material.opacity } else { 1.0 };
        let mut color = (material.albedo_at(&spot) * light) * share + material.glow;
        if let Some(pattern) = &material.glow_pattern {
            color += pattern(&spot);
        }
        if material.polish > 0.0 && behind.is_none() {
            let grazing = (1.0 - normal.dot(-view).abs()).clamp(0.0, 1.0);
            let strength = lerp(material.polish, 1.0, grazing.powi(5));
            for (mirror, reflection) in self.mirrors.iter().zip(reflections) {
                if mirror.normal.dot(panel.normal).abs() > 0.999 && (position - mirror.point).dot(mirror.normal).abs() < 0.02 {
                    let p = reflection.sample(screen.x * reflection.width as f32, screen.y * reflection.height as f32);
                    color = color * (1.0 - strength * 0.6) + v3(p[0], p[1], p[2]) * strength;
                }
            }
        }
        if share < 1.0 { color } else { self.hazed(color, depth) }
    }
}

/// Everything that can change from one drawing to the next.
pub struct Staging<'a> {
    pub bodies: Vec<&'a dyn Body>,
    pub light: CelLight,
    pub occluders: Vec<Occluder>,
    pub moving_light: V3,
}

pub const NOTHING: u32 = 0;
pub const FIRST_BODY_SURFACE: u32 = 1 << 24;

/// The raw picture at drawing resolution, before the samples are averaged.
pub struct Plate {
    pub width: usize,
    pub height: usize,
    pub color: Vec<V3>,
    pub depth: Vec<f32>,
    pub surface: Vec<u32>,
}

pub struct Take {
    pub canvas: Canvas,
    pub depth: Vec<f32>,
}

type Band<'a> = (usize, &'a mut [V3], &'a mut [f32], &'a mut [u32]);

impl Plate {
    fn new(width: usize, height: usize) -> Plate {
        Plate {
            width,
            height,
            color: vec![V3::ZERO; width * height],
            depth: vec![f32::MAX; width * height],
            surface: vec![NOTHING; width * height],
        }
    }

    pub fn bands(&mut self, rows: usize) -> impl ParallelIterator<Item = Band<'_>> {
        let size = self.width * rows;
        self.color
            .par_chunks_mut(size)
            .zip(self.depth.par_chunks_mut(size))
            .zip(self.surface.par_chunks_mut(size))
            .enumerate()
            .map(|(band, ((color, depth), surface))| (band, color, depth, surface))
    }

    /// Draws ink where two surfaces meet: thin lines on the set, strong lines on bodies.
    fn ink_edges(&mut self, set_line: &(dyn Fn(u32) -> (V3, f32) + Sync), light: &CelLight, focal: f32) {
        let (width, height) = (self.width, self.height);
        let (depth, surface) = (&self.depth, &self.surface);
        let pixel_size = 1.0 / (focal * height as f32);
        let body_reach = ((light.ink_width * height as f32 / 2160.0).round() as i32).max(1);
        let strength: Vec<(f32, bool)> = (0..width * height)
            .into_par_iter()
            .map(|index| {
                let (x, y) = ((index % width) as i32, (index / width) as i32);
                let (own, own_depth) = (surface[index], depth[index]);
                let own_is_body = own >= FIRST_BODY_SURFACE;
                let mut ink = 0.0f32;
                let mut body = false;
                let neighbours: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)];
                for (slot, (dx, dy)) in neighbours.into_iter().enumerate() {
                    if !own_is_body && slot >= 2 && slot != 2 {
                        break;
                    }
                    let reach = if own_is_body { body_reach } else { 1 };
                    let (nx, ny) = (x + dx * reach, y + dy * reach);
                    if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                        continue;
                    }
                    let other_index = ny as usize * width + nx as usize;
                    let other = surface[other_index];
                    let other_depth = depth[other_index];
                    if own_is_body {
                        let sample = pixel_size * own_depth;
                        let behind = other_depth > own_depth + 0.004 + 5.0 * reach as f32 * sample;
                        let seam = other != own && other_depth >= own_depth - 0.002 * own_depth;
                        // A valley between two rounded forms, such as neighbouring fingers.
                        let (ox, oy) = (x - dx * reach, y - dy * reach);
                        let valley = slot % 2 == 0 && ox >= 0 && oy >= 0 && ox < width as i32 && oy < height as i32 && {
                            let opposite = depth[oy as usize * width + ox as usize];
                            let rise = |side: f32| (own_depth - side) / (reach as f32 * sample * if slot < 4 { 1.0 } else { 1.414 });
                            let (a, b) = (rise(other_depth), rise(opposite));
                            a + b > 1.5 && a > 0.1 && b > 0.1
                        };
                        if behind || seam || valley {
                            body = true;
                            ink = 1.0;
                            break;
                        }
                    } else if other != own && other < FIRST_BODY_SURFACE && own != NOTHING && other != NOTHING {
                        let ((own_normal, own_line), (other_normal, other_line)) = (set_line(own), set_line(other));
                        let step = (own_depth - other_depth).abs() > 0.02 * own_depth.min(other_depth);
                        if step || own_normal.dot(other_normal).abs() < 0.95 {
                            ink = ink.max(own_line.min(other_line) * (1.0 - saturate(own_depth.min(other_depth) / 400.0)));
                        }
                    }
                }
                (ink, body)
            })
            .collect();
        self.color.par_iter_mut().zip(strength).for_each(|(color, (ink, body))| {
            if body {
                *color = color.lerp(light.ink, light.ink_opacity);
            } else if ink > 0.0 {
                *color = *color * (1.0 - ink);
            }
        });
    }

    fn develop(self, factor: usize) -> Take {
        let (width, height) = (self.width / factor, self.height / factor);
        let mut canvas = Canvas::new(width, height);
        let weight = 1.0 / (factor * factor) as f32;
        canvas.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let mut sum = V3::ZERO;
                for sy in 0..factor {
                    let start = (y * factor + sy) * self.width + x * factor;
                    for color in &self.color[start..start + factor] {
                        sum += *color;
                    }
                }
                let c = sum * weight;
                *pixel = [c.x, c.y, c.z, 1.0];
            }
        });
        let depth = (0..width * height)
            .into_par_iter()
            .map(|i| self.depth[(i / width) * factor * self.width + (i % width) * factor])
            .collect();
        Take { canvas, depth }
    }
}

impl Take {
    /// Blurs what lies away from the focus distance.
    pub fn focused(&self, distance: f32, aperture: f32, limit: f32) -> Canvas {
        const TAPS: usize = 40;
        let (width, height) = (self.canvas.width, self.canvas.height);
        let scale = height as f32 / 1080.0;
        let radius_at = |depth: f32| ((1.0 - distance / depth.min(1e5)).abs() * aperture).min(limit) * scale;
        let mut out = Canvas::new(width, height);
        out.pixels.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
            for (x, pixel) in row.iter_mut().enumerate() {
                let index = y * width + x;
                let own_depth = self.depth[index];
                let mut sum = self.canvas.pixels[index];
                let mut total = 1.0;
                let reach = limit * scale;
                for tap in 0..TAPS {
                    let r = ((tap as f32 + 0.5) / TAPS as f32).sqrt() * reach;
                    let (s, c) = (tap as f32 * 2.399_963).sin_cos();
                    let sx = (x as f32 + c * r).round().clamp(0.0, width as f32 - 1.0) as usize;
                    let sy = (y as f32 + s * r).round().clamp(0.0, height as f32 - 1.0) as usize;
                    let other = sy * width + sx;
                    let depth = self.depth[other];
                    let spread = if depth > own_depth { radius_at(depth).min(radius_at(own_depth)) } else { radius_at(depth) };
                    let weight = saturate(spread - r + 0.5);
                    if weight > 0.0 {
                        let p = &self.canvas.pixels[other];
                        for channel in 0..4 {
                            sum[channel] += p[channel] * weight;
                        }
                        total += weight;
                    }
                }
                *pixel = sum.map(|channel| channel / total);
            }
        });
        out
    }
}

fn scattered(normal: V3, a: f32, b: f32) -> V3 {
    let radius = a.sqrt();
    let (s, c) = (b * std::f32::consts::TAU).sin_cos();
    let side = if normal.x.abs() > 0.8 { v3(0.0, 1.0, 0.0) } else { v3(1.0, 0.0, 0.0) };
    let tangent = side.cross(normal).normalized();
    let other = normal.cross(tangent);
    (tangent * (c * radius) + other * (s * radius) + normal * (1.0 - a).max(0.0).sqrt()).normalized()
}

fn smoothed(light: &[V3], width: usize, height: usize) -> Vec<V3> {
    (0..light.len())
        .map(|i| {
            let (x, y) = ((i % width) as i32, (i / width) as i32);
            let mut sum = V3::ZERO;
            let mut total = 0.0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx >= 0 && ny >= 0 && nx < width as i32 && ny < height as i32 {
                        let weight = (2 - dx.abs()) as f32 * (2 - dy.abs()) as f32;
                        sum += light[ny as usize * width + nx as usize] * weight;
                        total += weight;
                    }
                }
            }
            sum / total
        })
        .collect()
}

/// The panel's outline on screen after cutting away what lies behind the camera.
fn visible_outline(panel: &Panel, camera: &Camera, width: usize, height: usize) -> Option<Vec<V2>> {
    const NEAR: f32 = 0.02;
    let corners = [panel.origin, panel.origin + panel.u, panel.origin + panel.u + panel.v, panel.origin + panel.v];
    let depth = |p: V3| (p - camera.eye).dot(camera.forward);
    let mut outline = Vec::with_capacity(5);
    for (i, a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % 4];
        let (da, db) = (depth(*a), depth(b));
        if da >= NEAR {
            outline.push(camera.project(*a, width, height).0);
        }
        if (da >= NEAR) != (db >= NEAR) {
            let cut = a.lerp(b, (NEAR * 1.001 - da) / (db - da));
            outline.push(camera.project(cut, width, height).0);
        }
    }
    let on_screen = outline.len() > 2
        && outline.iter().any(|p| p.x > 0.0)
        && outline.iter().any(|p| p.y > 0.0)
        && outline.iter().any(|p| p.x < width as f32)
        && outline.iter().any(|p| p.y < height as f32);
    on_screen.then_some(outline)
}

/// The pixels of one row that a convex outline covers.
#[inline(always)]
fn span(outline: &[V2], y: f32, width: usize) -> Option<(usize, usize)> {
    let (mut from, mut to) = (f32::MAX, f32::MIN);
    for (i, a) in outline.iter().enumerate() {
        let b = outline[(i + 1) % outline.len()];
        if (a.y <= y) != (b.y <= y) {
            let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
            from = from.min(x);
            to = to.max(x);
        }
    }
    let from = (from - 0.5).ceil().max(0.0);
    let to = (to - 0.5).ceil().min(width as f32);
    (from < to).then_some((from as usize, to as usize))
}

#[allow(clippy::too_many_arguments)]
fn fill_depth(
    panel: &Panel,
    index: u32,
    outline: &[V2],
    camera: &Camera,
    behind: Option<&Mirror>,
    width: usize,
    height: usize,
    first_row: usize,
    depth: &mut [f32],
    surface: &mut [u32],
) {
    let numerator = panel.plane - panel.normal.dot(camera.eye);
    let rows = depth.len() / width;
    let (top, bottom) = outline.iter().fold((f32::MAX, f32::MIN), |(low, high), p| (low.min(p.y), high.max(p.y)));
    if bottom < first_row as f32 || top > (first_row + rows) as f32 {
        return;
    }
    for row in 0..rows {
        let y = (first_row + row) as f32 + 0.5;
        let Some((from, to)) = span(outline, y, width) else { continue };
        let start = panel.normal.dot(camera.ray(0.5, y, width, height));
        let step = panel.normal.dot(camera.right) / (camera.focal * height as f32);
        // In a reflection only what lies beyond the mirror surface is visible.
        let (cut_top, cut_start, cut_step) = behind.map_or((0.0, 1.0, 0.0), |mirror| {
            (
                (mirror.point - camera.eye).dot(mirror.normal),
                mirror.normal.dot(camera.ray(0.5, y, width, height)),
                mirror.normal.dot(camera.right) / (camera.focal * height as f32),
            )
        });
        let depths = &mut depth[row * width + from..row * width + to];
        let surfaces = &mut surface[row * width + from..row * width + to];
        for (offset, (depth, surface)) in depths.iter_mut().zip(surfaces).enumerate() {
            let column = (from + offset) as f32;
            let distance = numerator / (start + step * column);
            if distance > 0.0 && distance < *depth && distance >= cut_top / (cut_start + cut_step * column) - 1e-3 {
                *depth = distance;
                *surface = index + 1;
            }
        }
    }
}
