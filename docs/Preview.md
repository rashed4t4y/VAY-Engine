# VAY Engine 1.2.0-alpha.1 testing guide

![Default scene captured from the 3D render target](viewport.png)

This experimental tab runs beside the existing 2D workspace. Each built-in scene has its own edits, camera and undo history. The renderer transforms triangles and computes flat lighting on the CPU. A separate wgpu pass handles rasterization and depth testing.

## Try it

For these checks, build the current preview branch on Windows, Linux or macOS with `cargo run --locked` from a writable checkout. Follow the README prerequisites. The published alpha predates the glTF example. Keep stable projects backed up.

1. Select **3D Preview** at the top of the launcher. Left drag to orbit, right drag to pan and scroll to zoom.
2. Click where the two cubes overlap. Check that Copper is selected. Move it aside with Position X and click the newly exposed teal cube. Rotate it and change its scale.
3. Move the sphere out of view. Select **Sphere** in the inspector and click **Frame selected**. The camera centers on the sphere and adjusts the zoom while keeping the orbit angle. For a large object in a narrow panel, widen the viewport if you reach the zoom limit.
4. Resize the inspector and window. Move between displays with different scaling if available. Check the sphere stays round and clicking near its edge selects it accurately.
5. Orbit, pan and zoom, then click **Reset camera**. The opening view should return. Check that the sphere is still selected and the edited transforms are unchanged.
6. Switch back to **2D**, open Copper Crossing and play it. Switch tabs again. Edits should persist across tab switches. **Reset scene and camera** restores the active sample and clears its history. It leaves saved snapshots alone.

Here is the 700 × 420 preview after moving Teal to X = 8 and choosing **Frame selected**. The camera follows the selection once. You can still orbit and pan freely.

![Teal centered in the viewport with its edited X position visible in the inspector](viewport-frame-selected.png)

## One mesh, two instances

![Copper selected in front of Teal in the glTF preview](instances.png)

These two checks come from [Abdur Rahman Ohi’s 3D roadmap](https://github.com/vaytechlounge/VAY-Engine/blob/1b15e93b3130ac3e62920ca1b3cfed74b925057b/README.md#roadmap).

> Save a scene, reopen it, move one object and undo without affecting its neighbors.
>
> Load two instances of one mesh under different parents. Pick the nearer one, frame it and undo a move without changing the other.

Open **3D Preview** and select **glTF instances**. The editor reads [instances.glb](instances.glb) from the executable. Two child nodes share one 80-triangle crystal. Each parent translates, rotates and scales its child. Colors are editor tints. A glTF viewer may show both crystals in the same color.

1. Click the overlap at the center of the viewport. **Copper** (node 3) should win over **Teal** (node 1). Click **Frame selected**. Copper should fit the view. Choose **Reset camera** to see the overlap again.
2. Drag Copper’s local **Position X** from 0.25 to about 4 in one motion. Click the same spot. Teal should be selected and its local X should still be −0.25.
3. With Teal selected, click **Undo** once. Copper should return to the overlap. **Redo** should move only Copper. Each sample keeps its own last 64 transform edits.
4. Choose **Save**, restart the editor, select **glTF instances** and click **Reopen**. Check that the selection and local transforms return. Move one instance, undo and check its neighbor again.

**Save** replaces one snapshot per sample in the working directory under `.vay-preview/` (`primitives.json`, `instances.json` or `nested.json`). **Reopen** replaces unsaved edits in that sample and starts with its default camera and an empty history. A failed load leaves the active scene intact. Closing the editor loses unsaved edits.

## Nested parent transforms

[Abdur Rahman Ohi proposed the next test](https://github.com/vaytechlounge/VAY-Engine/pull/7#issuecomment-8128860583) after the two-instance example.

> How about rotating the parent and applying nonuniform scale one level above it?

Choose **3D Preview → Nested**. In [nested.glb](nested.glb), Copper sits under **Stretch / Pivot / Copper**. Pivot rotates 35° around Z. Stretch scales X, Y and Z by 1.35, 0.72 and 1.10. The order matters. Copper’s local X now moves it up and right. Teal stays under its original parent.

1. Click the overlap at the center. **Copper** (node 3) should be selected. Choose **Frame selected** and narrow the window. Frame it again. [All tips should fit](nested-frame.png) and clicking the center should still pick Copper.
2. Choose **Reset camera**. Drag Copper’s **Position X** from 0.25 to 2.50 in one motion. Click the same spot. Check that **Teal** (node 1) is selected at X = −0.25.
3. With Teal selected, press **Undo** once. Copper should return to the overlap while Teal remains selected. Select Copper to verify X = 0.25. **Redo** moves Copper again.

| After moving Copper and clicking Teal | After one undo with Teal selected |
| --- | --- |
| ![Teal exposed at the center](nested-move.png) | ![Copper restored with Teal still selected](nested-undo.png) |

Switch between the three samples, then return to **Nested**. Check that its camera, selection and edits persist. Save, reset and reopen to check the local transforms against the original parents.

Both glTF examples use bundled static assets. External file import, materials, animation, 3D physics and 3D game export are outside this preview. Run `cargo run --locked -- --self-test` for a headless pick, frame, move and undo check. Run `cargo test --locked nested_` for the hierarchy regressions.

## Report results or contribute

Comment on the [preview test issue](https://github.com/vaytechlounge/VAY-Engine/issues?q=is%3Aissue+3D+preview) with OS, GPU, driver, display scaling, steps tried and what happened. Passing results help too. Crop private information out of screenshots. Follow SECURITY.md for sensitive reports.

For a code contribution, fork the repository, branch from experimental/3d-viewport and target that branch in your pull request. See CONTRIBUTING.md for standard checks. With a local GPU or software adapter, run `cargo test --locked gpu_depth_readback -- --ignored` to check rendered pixels at multiple sizes.
