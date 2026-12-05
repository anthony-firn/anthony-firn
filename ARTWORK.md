# Profile artwork

`assets/avatar.png` is an actual render of procedural CAD geometry from
[Emergence](https://github.com/anthony-firn/emergence). No generative image
model, AI textures, stock images or composited backgrounds are used.

The subject is a 100 mm spherical sample of a gyroid network, with a 52 mm
period. Emergence's CAD kernel intersects the implicit gyroid with a sphere
and tessellates the result with surface nets on a 0.3 mm grid (1.6 million
triangles). Surface nets cannot place a sharp edge, so the scene moves each
vertex in a grid cell crossed by both surfaces onto their exact
intersection curve, and averages the smooth-shading normals separately on
each side of that edge. Its native Rust RGB path tracer renders the mesh,
a satin metal material, three rectangular studio lights and a dark ground
plane. Geometry and material settings are prescribed for this scene; the
optical parameters are artistic estimates.

The 1024 × 1024 image is supersampled. The path tracer renders 2048 × 2048
pixels at 256 samples per pixel, with deterministic sample seeds and up to
24 path interactions, and applies the renderer's conventional
geometry-guided noise filter at that resolution. A Mitchell–Netravali
filter (B = C = 1/3) then resamples the image to 1024 × 1024 in linear
light, before the exposure curve and sRGB encoding. There is no sharpening
and no generative editing. The square composition leaves room for GitHub's
circular avatar crop; GitHub stores avatars at up to 460 px, so the larger
source keeps edges clean after its resampling.

## Reproduce

The complete scene is in [`render/src/main.rs`](render/src/main.rs).
It uses Emergence revision `7b515b2cedf2e50a6b42f876459a0e3d22f5eeef` and the
dependencies in `render/Cargo.lock`.

Check out `anthony-firn/emergence` alongside this repository, then run from
the profile repository root:

```sh
cargo run --locked --release --manifest-path render/Cargo.toml -- render/output/final 1024 256 2
cp render/output/final/avatar.png assets/avatar.png
python3 -c "from PIL import Image, PngImagePlugin as P; i = P.PngInfo(); i.add(b'sRGB', b'\0'); Image.open('assets/avatar.png').save('assets/avatar.png', optimize=True, pnginfo=i)"
```

The arguments are the output width, samples per pixel and the
supersampling factor. The last line re-compresses the PNG losslessly; the
pixels are unchanged. The full render took 39 minutes on 12 threads of a
16-thread CPU. The renderer also saves the image without the noise filter
(resampled the same way), a linear-light PFM at the rendered resolution and
run settings in the ignored output directory. Previews can use `256 32` in
place of `1024 256 2`.

## Project screenshots

`assets/emergence-cad.webp` shows the live Emergence CAD interface.
`assets/emberwake.webp` is a capture of the browser game.
These are application screenshots.

`assets/emergence-drawings.webp` shows the CAD prototype's drawing output.
`assets/fairground.webp` is a capture of the live Fairground app after
dismissing its introductory topic-selection screen, without posting or
signing in.

## README headers

`assets/profile-header.png` and `assets/profile-header-mobile.png` reuse
the native avatar render above, resampled to 512 px with Pillow's Lanczos
filter. The rendered subject stays intact. A Pillow script extends its edge
colors behind the typography and positions the render for wide and narrow
screens. No generative image model is used.

Regenerate both headers from the profile repository root:

```sh
python render/profile_header.py
```

The script requires Pillow, the system Lato Regular/Heavy fonts and DejaVu
Sans Mono. On Debian or Ubuntu, the font packages are `fonts-lato` and
`fonts-dejavu-core`. The README uses a `<picture>` source to choose the
mobile composition at viewport widths up to 600 pixels.
