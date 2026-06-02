# docs/assets

Static media (screenshots, GIFs) referenced from the project README and docs.

## Swapping the README image

`demo.svg` is a placeholder. Replace it with a real screenshot or demo GIF:

- **Still screenshot:** use PNG (lossless, sharp text). Add `demo.png` and
  update the path in [`../../README.md`](../../README.md).
- **Animated demo:** add `demo.gif` and point the README at it. Keep GIFs
  short and cropped — they live in git history forever, so aim for well
  under a few MB (tools: `gifski`, `ffmpeg`, `vhs` for terminal demos).

The README references this with a width-capped HTML `<img>` so the image
stays a reasonable size:

```html
<p align="center">
  <img src="docs/assets/demo.svg" alt="BraneDB demo" width="700">
</p>
```

Use **relative paths** so the image renders on GitHub, npm, and docs mirrors.
