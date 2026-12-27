# VAY Engine 1.2.0-alpha.1 testing guide

![Default scene captured from the 3D render target](viewport.png)

This experimental tab runs beside the existing 2D workspace. The scene is temporary. There is no 3D save, import, game export or physics yet. The renderer transforms triangles and computes flat lighting on the CPU. A separate wgpu pass handles rasterization and depth testing.

## Try it

Extract the unsigned Windows x64 portable ZIP to a fresh writable folder and start vay-engine.exe. Keep stable projects backed up. On Linux, follow the README prerequisites and run `cargo run --locked` on the experimental/3d-viewport branch.

1. Select **3D Preview** at the top of the launcher. Left drag to orbit, right drag to pan and scroll to zoom.
2. Click where the two cubes overlap. Check that Copper is selected. Move it aside with Position X and click the newly exposed teal cube. Rotate it and change its scale.
3. Move the sphere out of view. Select **Sphere** in the inspector and click **Frame selected**. The camera centers on the sphere and adjusts the zoom while keeping the orbit angle. For a large object in a narrow panel, widen the viewport if you reach the zoom limit.
4. Resize the inspector and window. Move between displays with different scaling if available. Check the sphere stays round and clicking near its edge selects it accurately.
5. Orbit, pan and zoom, then click **Reset camera**. The opening view should return. Check that the sphere is still selected and the edited transforms are unchanged.
6. Switch back to **2D**, open Copper Crossing and play it. Switch tabs again. Edits should persist across tab switches. **Reset scene and camera** discards all edits, as does exiting the editor.

Here is the 700 × 420 preview after moving Teal to X = 8 and choosing **Frame selected**. The camera follows the selection once. You can still orbit and pan freely.

![Teal centered in the viewport with its edited X position visible in the inspector](viewport-frame-selected.png)

## Report results or contribute

Comment on the [preview test issue](https://github.com/vaytechlounge/VAY-Engine/issues?q=is%3Aissue+3D+preview) with OS, GPU, driver, display scaling, steps tried and what happened. Passing results help too. Crop private information out of screenshots. Follow SECURITY.md for sensitive reports.

For a code contribution, fork the repository, branch from experimental/3d-viewport and target that branch in your pull request. See CONTRIBUTING.md for standard checks. With a local GPU or software adapter, run `cargo test --locked gpu_depth_readback -- --ignored` to check rendered pixels at multiple sizes.
