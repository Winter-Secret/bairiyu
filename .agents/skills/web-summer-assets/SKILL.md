---
name: web-summer-assets
description: Use Summer assets (GLB models, textures, audio) in a Web Only game written in Rust with wgpu. Use when the game needs a model, a picture, a sound or music, or when an asset does not load in the browser.
---

# Summer assets in a Web Only game

## Get the asset

Use the same Summer tools as in any game: search the Summer asset store and import, or generate. Put every asset under `res://assets/...`. `res://` is the game folder, so the files are in `assets/`.

Summer also writes a small `.import` file next to each asset. Ignore those.

## Load it at run time

trunk copies `assets/` next to the build. The game fetches `./assets/<path>`. Use a relative path, so the published game works too.

`Cargo.toml`: add `"Response"` to the `web-sys` features, and the crates you need:

```toml
gltf = { version = "1", default-features = false, features = ["utils"] }
image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }
```

Fetch bytes:

```rust
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

pub async fn load_bytes(url: &str) -> Result<Vec<u8>, String> {
    let window = web_sys::window().ok_or("no window")?;
    let response: web_sys::Response = JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|e| format!("{e:?}"))?
        .dyn_into()
        .map_err(|_| "not a response")?;
    if !response.ok() {
        return Err(format!("{url}: HTTP {}", response.status()));
    }
    let buffer = JsFuture::from(response.array_buffer().map_err(|e| format!("{e:?}"))?)
        .await
        .map_err(|e| format!("{e:?}"))?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}
```

Load assets in `start()` before the first frame, and keep the wgpu buffers and textures in `Game`.

## GLB model

```rust
let glb = gltf::Gltf::from_slice(&bytes).map_err(|e| e.to_string())?;
let blob = glb.blob.as_deref();
for mesh in glb.document.meshes() {
    for primitive in mesh.primitives() {
        let reader = primitive.reader(|buffer| match buffer.source() {
            gltf::buffer::Source::Bin => blob,
            gltf::buffer::Source::Uri(_) => None,
        });
        let positions: Vec<[f32; 3]> = reader.read_positions().ok_or("no positions")?.collect();
        let normals: Vec<[f32; 3]> = reader.read_normals().map(|n| n.collect()).unwrap_or_default();
        let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0).map(|t| t.into_f32().collect()).unwrap_or_default();
        let indices: Vec<u32> = reader.read_indices().map(|i| i.into_u32().collect()).unwrap_or_default();
        // Upload to a vertex buffer and an index buffer.
    }
}
```

- Apply each node's transform (`node.transform().matrix()`), or parts land in the wrong place.
- The base color picture is in the GLB: `primitive.material().pbr_metallic_roughness().base_color_texture()`, then its image view in `blob`. Decode it like any texture.
- Skinned animation needs the joints, weights and animation channels. Do it only when the game needs it.

## Texture

```rust
let rgba = image::load_from_memory(&bytes).map_err(|e| e.to_string())?.to_rgba8();
let size = wgpu::Extent3d { width: rgba.width(), height: rgba.height(), depth_or_array_layers: 1 };
let texture = device.create_texture(&wgpu::TextureDescriptor {
    label: None,
    size,
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: wgpu::TextureFormat::Rgba8UnormSrgb,
    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    view_formats: &[],
});
queue.write_texture(
    wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
    &rgba,
    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * rgba.width()), rows_per_image: None },
    size,
);
```

Keep textures at 2048 px or smaller for the WebGL 2 fallback and for load time.

## Audio

Add `"HtmlAudioElement"` and `"HtmlMediaElement"` to the `web-sys` features.

```rust
let audio = web_sys::HtmlAudioElement::new_with_src("./assets/audio/jump.ogg").map_err(|e| format!("{e:?}"))?;
let _ = audio.play();
```

A browser plays sound only after the person clicked or pressed a key. Start music from the first input, not from `start()`.

## When an asset does not load

- Check the path: the file must be under `assets/`, and the URL starts with `./assets/`.
- Read the page errors: WebViewRead {surface: "web"} returns them as `errors` (`web-build-and-run`). An error the game only returns, such as `load_bytes`'s `<url>: HTTP 404`, shows there only when the game panics with it or logs it.
- Size matters in the browser. Prefer small GLB files and compressed audio (ogg, mp3).
