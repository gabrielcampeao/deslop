# 6. Image slop

## Visual tells

| Tell | Notes |
| --- | --- |
| Glow, bloom, lens flare | The default "epic" look of image models |
| Waxy skin and plastic surfaces | Over smoothed detail |
| Teal and orange grading, purple and cyan neon | Most rewarded palettes in the training data |
| Gradients on flat diagrams | Diagrams should be flat and readable |
| Text that almost reads | Garbled labels inside generated images |
| Symmetry and centered subjects | Safe composition |
| Hands, ears, jewelry, reflections that do not match | Classic generation artifacts |

## Hidden tells

Generated and edited images often carry metadata: EXIF camera and GPS fields from source photos, XMP with the generating tool and prompt, C2PA manifests, PNG text chunks with generation parameters, editor namespaces in SVG. Some of that is useful provenance (C2PA exists for exactly this purpose). The rule here is about your own diagrams and screenshots: publish them clean, and keep provenance where you decide to keep it, not where a tool left it.

Model output fed back into training loses diversity or quality unless fresh real data keeps coming in (Alemohammad et al. 2023, `2307.01850`).

## Rules for diagrams in this repository

* Flat fills, no filters, no gradients, no shadows.
* Five colors or fewer per file, one accent.
* No metadata, no editor namespaces, no comments.
* Text as real SVG text so it stays searchable.

## What deslop does here

`deslop check` flags filters, blur, shadows, gradients and wide palettes in SVG. `deslop strip` removes SVG comments, metadata, RDF and editor data, PNG text, EXIF and time chunks, and JPEG EXIF, XMP, IPTC, MPF, comments and trailing bytes, keeping ICC color profiles and pixel data.
