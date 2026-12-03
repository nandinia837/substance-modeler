<h1 align="center">Substance Modeler - Voxel Sculpting and 3D Modeling Tool on Windows 10/11</h1>

<p align="center"><i>Substance Modeler is a voxel-based modeling application from Adobe that lets artists sculpt, combine, and retopologize 3D shapes without worrying about mesh topology along the way. It is aimed at environment artists and concept designers who need to block out forms quickly and refine them later.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2ea44f?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Substance Modeler on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://nandinia837.github.io/substance-modeler/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Substance Modeler

Substance Modeler is a voxel-based 3D modeling program made by Adobe as part of the Substance family of tools. Instead of pushing vertices around a polygon mesh, you build and carve shapes out of a dense voxel volume, which means you can merge, cut, and stretch forms freely and let the software regenerate clean geometry afterward. That separates it from conventional polygonal modelers, where every boolean or major reshape tends to demand manual cleanup.

The program was built for people who design environments, props, and hard-surface concepts and want to iterate on silhouette and volume before committing to a final mesh. On Windows it works with common interchange formats such as OBJ, FBX, glTF, and USD, and it sits comfortably next to a game engine or a texturing pipeline: you sculpt and lay out forms here, then send the result onward for UV work, baking, or assembly in another application.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (version 1909 or later) | Windows 11 64-bit |
| CPU | Quad-core Intel or AMD, 2.5 GHz | Eight-core Intel or AMD, 3.5 GHz or faster |
| RAM | 16 GB | 32 GB or more |
| GPU | DirectX 11 capable card with 4 GB VRAM | DirectX 12 capable card with 8 GB VRAM or more |
| Storage | 10 GB free space for installation | SSD with 20 GB free space for projects and cache |
| Input | Two-button mouse with scroll wheel | Pressure-sensitive pen tablet plus mouse |

## What It Does

* Sculpts solid forms by adding, subtracting, and smoothing voxel volume with a brush, so shapes grow and erode like clay.
* Combines separate parts with boolean union, subtraction, and intersection operations that stay editable after the fact.
* Converts voxel results into a polygon mesh through adaptive tessellation, producing denser geometry where detail exists and lighter geometry on flat areas.
* Organizes work into non-destructive layers, so sculpt strokes, booleans, and material assignments can be toggled, reordered, or removed later.
* Paints color and material information directly onto the voxel surface without a separate UV unwrap step.
* Imports reference meshes and scanned assets as starting volumes for kitbashing and detail work.
* Exports finished results to OBJ, FBX, glTF, and USD for use in other modeling, texturing, or engine tools.

## Why It's Useful

Blocking out a scene usually means fighting topology. You boolean two shapes together in a polygon modeler and end up with overlapping faces and bad normals that take an hour to fix. In Substance Modeler the same operation is a layer you can adjust or delete, so experimenting with a building's massing or a prop's silhouette costs seconds instead of cleanup time.

Concept work benefits most from this. When a designer is still deciding what a shape should be, being able to push volume around freely, slice it apart, and merge it back together keeps the focus on form rather than on edge flow. You can explore many variations in the time it used to take to make one clean version.

It also shortens the handoff. Because adaptive tessellation regenerates the mesh from the volume, the exported model arrives with reasonable polygon density instead of the messy result of stacked booleans. That saves a retopology pass and gets assets into texturing or a game engine sooner.

## Getting Started

1. Download the installer from the Adobe Substance 3D page and run it, signing in with an Adobe ID when prompted.
2. Launch Substance Modeler from the Start menu and create a new project from the welcome screen.
3. Open Edit > Preferences and set the project cache folder to a location on an SSD with plenty of free space.
4. Pick the Clay brush from the toolbar, choose a base resolution for the volume, and drag on the canvas to form your first shape.
5. Add a second shape with the Add brush, then use the Boolean tool to union the two and confirm the result appears as a separate layer in the layer stack.

## Common Tasks

**Block out a building volume.** Create a new project, drag out a box with the Add brush, then use the Boolean subtract tool to carve window openings. Each operation appears as a layer you can revisit later.

**Merge a sculpted prop with an imported mesh.** Choose File > Import and load an OBJ or FBX reference, then use the Boolean union tool to fuse it with your voxel sculpt and smooth the seam with the Smooth brush.

**Export a finished model as a game-ready mesh.** Open the Export panel, choose FBX or glTF, set a target polygon density for adaptive tessellation, and write the file to your project folder.

**Try an alternative shape without losing the original.** Duplicate the layer stack, hide the original, and sculpt on the copy. Toggle visibility between the two stacks to compare versions before committing.

## FAQ

### Can Substance Modeler open existing polygon meshes?

Yes. It imports OBJ, FBX, glTF, and USD files and converts them into voxel volumes you can sculpt on, which is useful for kitbashing or refining a blockout that started elsewhere.

### Does the voxel workflow produce very heavy meshes?

Not necessarily. Adaptive tessellation rebuilds the surface from the volume with detail-aware density, so flat regions stay light while sculpted areas keep their resolution. You set the target density during export.

### Can I go back and change a boolean after sculpting on top of it?

Yes, as long as the operation lives in the layer stack. Layers can be reordered, muted, or deleted, and the model rebuilds to reflect the change.

### Does it need a pen tablet to work well?

A mouse works for blocking out and boolean operations, but a pressure-sensitive tablet makes the sculpting brushes far more controllable, especially for detail passes and smoothing.

## Notes

Substance Modeler is a product of Adobe and is distributed through Adobe's Substance 3D lineup. Adobe, Substance, and Substance Modeler are trademarks of Adobe Inc. Feature availability and licensing terms are set by Adobe and may change between releases.