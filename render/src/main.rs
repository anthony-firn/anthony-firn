//! Actual Emergence CAD geometry rendered with its native RGB path tracer.
//! No image generation, external textures, backgrounds, or compositing.
use cad::{kits::lattice::TpmsSpec, surface_nets, Grid3, Solid, TriMesh};
use radiation::math::Vec3;
use std::{collections::HashMap, path::PathBuf, time::Instant};
use viz::{
    pbr::{self, AreaLight, Bsdf, Mesh, Object, Shape, World},
    Camera, Image,
};

/// Tessellation grid spacing: 0.3 mm, about two output pixels at 1024 px.
const CELL: f64 = 0.0003;

fn softbox(centre: [f64; 3], width: f64, height: f64, radiance: [f64; 3]) -> AreaLight {
    let centre = Vec3(centre);
    let normal = (Vec3([0., 0., 0.06]) - centre).unit();
    let u = Vec3([0., 0., 1.]).cross(normal).unit() * width;
    let v = normal.cross(u.unit()) * height;
    AreaLight {
        corner: centre - u * 0.5 - v * 0.5,
        u,
        v,
        radiance,
    }
}

fn display(image: &Image) -> Image {
    Image {
        width: image.width,
        height: image.height,
        // Estimated photographic exposure with an exponential highlight shoulder.
        pixels: image
            .pixels
            .iter()
            .map(|p| p.map(|c| 1. - (-1.25 * c.max(0.)).exp()))
            .collect(),
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Surface nets places one vertex per grid cell on whichever surface is
/// nearer, so where the gyroid meets the sphere the sharp edge comes out
/// serrated at the cell size. Move the vertex of every cell that both
/// surfaces cross onto their exact intersection curve, found by
/// Gauss–Newton on the two implicit fields. Returns how many moved.
fn project_creases(mesh: &mut TriMesh, a: &Solid, b: &Solid, grid: &Grid3) -> usize {
    let h = grid.spacing;
    let mut moved = 0;
    for vertex in &mut mesh.vertices {
        let cell: [f64; 3] = std::array::from_fn(|k| {
            grid.origin[k] + h[k] * ((vertex[k] - grid.origin[k]) / h[k]).floor()
        });
        let crosses = |s: &Solid| {
            let signs: Vec<bool> = (0..8)
                .map(|c| {
                    s.sdf(std::array::from_fn(|k| {
                        cell[k] + h[k] * ((c >> k) & 1) as f64
                    })) < 0.
                })
                .collect();
            signs.contains(&true) && signs.contains(&false)
        };
        if !(crosses(a) && crosses(b)) {
            continue;
        }
        let mut p = *vertex;
        for _ in 0..8 {
            let (fa, fb) = (a.sdf(p), b.sdf(p));
            let (ga, gb) = (a.gradient(p, 0.05 * h[0]), b.gradient(p, 0.05 * h[0]));
            let (aa, ab, bb) = (dot(ga, ga), dot(ga, gb), dot(gb, gb));
            let det = aa * bb - ab * ab;
            if det <= 1e-12 * aa * bb {
                break;
            }
            // Minimum-norm step that zeroes both linearised fields.
            let la = (bb * fa - ab * fb) / det;
            let lb = (aa * fb - ab * fa) / det;
            p = std::array::from_fn(|k| p[k] - la * ga[k] - lb * gb[k]);
        }
        let on_crease = a.sdf(p).abs() < 1e-7 && b.sdf(p).abs() < 1e-7;
        // Accept points up to one cell beyond the vertex's own cell.
        let near = (0..3).all(|k| p[k] >= cell[k] - h[k] && p[k] <= cell[k] + 2. * h[k]);
        if on_crease && near {
            *vertex = p;
            moved += 1;
        }
    }
    moved
}

/// Give the sphere faces their own copies of the vertices they use, so the
/// smooth shading normals are averaged on each side of the sharp edge and
/// not across it. Positions are unchanged, so the surface stays closed.
fn split_shading(mesh: TriMesh, a: &Solid, b: &Solid) -> TriMesh {
    let distance = |s: &Solid, p| {
        let g = s.gradient(p, 1e-5);
        s.sdf(p).abs() / dot(g, g).sqrt()
    };
    let mut vertices = mesh.vertices.clone();
    let mut copies: HashMap<u32, u32> = HashMap::new();
    let mut triangles = mesh.triangles.clone();
    for triangle in &mut triangles {
        let centre: [f64; 3] = std::array::from_fn(|k| {
            triangle
                .iter()
                .map(|&i| mesh.vertices[i as usize][k])
                .sum::<f64>()
                / 3.
        });
        if distance(b, centre) >= distance(a, centre) {
            continue;
        }
        for index in triangle.iter_mut() {
            *index = *copies.entry(*index).or_insert_with(|| {
                vertices.push(mesh.vertices[*index as usize]);
                (vertices.len() - 1) as u32
            });
        }
    }
    TriMesh::new(vertices, triangles)
}

/// Separable Mitchell–Netravali (B = C = 1/3) resampling in linear light:
/// the standard reconstruction filter for a supersampled render.
fn downsample(image: &Image, size: usize) -> Image {
    fn mitchell(x: f64) -> f64 {
        let (b, c, x) = (1. / 3., 1. / 3., x.abs());
        (if x < 1. {
            (12. - 9. * b - 6. * c) * x.powi(3) + (-18. + 12. * b + 6. * c) * x * x + (6. - 2. * b)
        } else if x < 2. {
            (-b - 6. * c) * x.powi(3)
                + (6. * b + 30. * c) * x * x
                + (-12. * b - 48. * c) * x
                + (8. * b + 24. * c)
        } else {
            0.
        }) / 6.
    }
    let taps = |n: usize| -> Vec<Vec<(usize, f64)>> {
        let scale = n as f64 / size as f64;
        (0..size)
            .map(|i| {
                let centre = (i as f64 + 0.5) * scale;
                let lo = (centre - 2. * scale).floor().max(0.) as usize;
                let hi = ((centre + 2. * scale).ceil() as usize).min(n);
                let w: Vec<(usize, f64)> = (lo..hi)
                    .map(|j| (j, mitchell((j as f64 + 0.5 - centre) / scale)))
                    .collect();
                let total: f64 = w.iter().map(|t| t.1).sum();
                w.into_iter().map(|(j, v)| (j, v / total)).collect()
            })
            .collect()
    };
    let (tx, ty) = (taps(image.width), taps(image.height));
    let mut rows = Image::new(size, image.height);
    for y in 0..image.height {
        for (x, t) in tx.iter().enumerate() {
            let p = &mut rows.pixels[y * size + x];
            for &(j, w) in t {
                (0..3).for_each(|k| p[k] += w * image.pixels[y * image.width + j][k]);
            }
        }
    }
    let mut out = Image::new(size, size);
    for (y, t) in ty.iter().enumerate() {
        for x in 0..size {
            let p = &mut out.pixels[y * size + x];
            for &(j, w) in t {
                (0..3).for_each(|k| p[k] += w * rows.pixels[j * size + x][k]);
            }
        }
    }
    out
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().map(String::as_str).unwrap_or("output"));
    let width: usize = args.get(1).map(|v| v.parse()).transpose()?.unwrap_or(1024);
    let samples: usize = args.get(2).map(|v| v.parse()).transpose()?.unwrap_or(256);
    let supersample: usize = args.get(3).map(|v| v.parse()).transpose()?.unwrap_or(2);
    if !(64..=2048).contains(&width)
        || !(1..=4096).contains(&samples)
        || !(1..=4).contains(&supersample)
    {
        return Err(
            "Use a width of 64–2048, 1–4096 samples per pixel and 1–4× supersampling.".into(),
        );
    }
    let rendered = width * supersample;
    std::fs::create_dir_all(&out)?;
    let started = Instant::now();

    // A 100 mm spherical sample of a gyroid network. These are prescribed
    // design dimensions, not the result of a manufacturing or physics solve.
    let periodic = TpmsSpec::new("gyroid", 0.052).solid();
    let sphere = Solid::sphere([0.; 3], 0.05);
    let solid = Solid::intersection(vec![periodic.clone(), sphere.clone()]);
    let grid = Grid3::covering(solid.bbox(), CELL, 2)?;
    let mut geometry = surface_nets(&solid, &grid, 2);
    let creases = project_creases(&mut geometry, &periodic, &sphere, &grid);
    let report = geometry.report();
    eprintln!("Gyroid mesh: {report:?}; {creases} vertices projected onto the sharp edges");
    let mut geometry = split_shading(geometry, &periodic, &sphere);
    for vertex in &mut geometry.vertices {
        vertex[2] += 0.0505;
    }

    // Artistic estimates for a neutral, satin metal; not measured optical
    // constants for a specified alloy. Lighting is relative RGB radiance.
    let metal = Bsdf::Conductor {
        index: [1.4, 1.4, 1.4],
        extinction: [5.0, 5.0, 5.0],
        alpha: [0.15, 0.15],
    };
    let objects = vec![
        Object::new(Shape::Mesh(Mesh::new(geometry, true)), metal),
        Object::new(
            Shape::Quad {
                corner: Vec3([-20., -20., 0.]),
                u: Vec3([40., 0., 0.]),
                v: Vec3([0., 40., 0.]),
            },
            Bsdf::Diffuse {
                albedo: [0.016, 0.022, 0.035],
            },
        ),
    ];
    let lights = vec![
        softbox([-0.17, -0.11, 0.27], 0.13, 0.18, [10.0, 10.5, 11.0]),
        softbox([0.13, 0.07, 0.15], 0.065, 0.14, [3.2, 6.0, 9.0]),
        softbox([-0.20, 0.12, 0.20], 0.05, 0.12, [12.0, 6.5, 2.7]),
    ];
    let world = World::new(objects, lights, [0.08, 0.10, 0.15]);
    let camera = Camera::looking_at([0.135, -0.21, 0.145], [0., 0., 0.051], 33_f64.to_radians());
    let image = pbr::render_rows(&world, &camera, rendered, rendered, samples, 0, rendered);
    image.write_pfm(out.join("linear.pfm"))?;
    display(&downsample(&image, width)).write_png(out.join("unfiltered.png"), 1.)?;
    let filtered = pbr::denoise(&world, &camera, &image);
    display(&downsample(&filtered, width)).write_png(out.join("avatar.png"), 1.)?;
    let elapsed = started.elapsed().as_secs_f64();
    std::fs::write(out.join("settings.json"), format!(
        "{{\"width\":{width},\"rendered_width\":{rendered},\"samples_per_pixel\":{samples},\"seconds\":{elapsed:.3},\"mesh_spacing_m\":{CELL},\"noise_filter\":\"geometry-guided, at rendered width\",\"downsampling\":\"Mitchell-Netravali B=C=1/3, linear light\",\"image_generation\":false}}\n"
    ))?;
    eprintln!(
        "Saved {} ({rendered} px, {samples} spp, downsampled to {width} px) in {elapsed:.1}s",
        out.display()
    );
    Ok(())
}
