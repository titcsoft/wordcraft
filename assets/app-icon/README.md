# WordCraft app icon

One of the icons of the Lanto office suite, drawn by titcsoft for this fork: a rounded tile in
Lanto blue `#0054b6`, and on it three lines of text in three shades, white, `#a9cdfa` and `#5e9fec`, and the orange dot `#f0a030` at the head of the first.
Lanto shows the same drawing beside the files this app opens
(`apps/web/src/components/office-file-icon.tsx` there): change one, change both.

It replaces upstream's icon. It is original geometry, not modelled on any vendor's logo.

## Geometry

A 512 × 512 viewBox and a rounded square (`rx=120`). At 24 px and less the drawing is
`wordcraft-small.svg`, which has thicker lines, further apart. Windows and Linux use the full tile. The macOS
icons (`.icns`, `wordcraft-macos-512.png`) sit on Apple's grid: an 824/1024 body with a transparent
margin.

## Files

| File | Use |
|---|---|
| `wordcraft.svg` | Canonical artwork; also `hicolor/scalable` |
| `wordcraft-small.svg` | The drawing for 24 px and less |
| `wordcraft-1024.png` | 1024 px render of the full tile |
| `wordcraft-macos-512.png` | Runtime Dock icon on macOS (embedded by the app) |
| `wordcraft.icns` | macOS bundle icon (`CFBundleIconFile`) |
| `wordcraft.ico` | Windows exe icon, 16–256 px (embedded by `apps/wordcraft/build.rs`), and the favicon of the editor in Lanto |
| `hicolor/<size>/apps/ai.storyteller.wordcraft.png` | Linux icon theme, 16–512 px; the 256 px one is also the runtime window icon on Windows and Linux |
| `hicolor/scalable/apps/ai.storyteller.wordcraft.svg` | Linux scalable icon |

The app ID is `ai.storyteller.wordcraft`.

## Regenerate

Edit both `.svg` masters, then run `packaging/icons.sh`. It needs `resvg`, and `iconutil` for the
`.icns` (macOS only). It packs the `.ico` with `cargo xtask ico`.

## Nightly channel

This fork ships no Nightly. The Nightly files are still upstream's and show upstream's earlier
artwork, so `packaging/nightly-icons.py --check` fails here and `packaging/icons.sh` leaves them
alone. What follows is upstream's description of them.

The Nightly icons keep the drawing, its alpha and the macOS padding exactly as the stable renders
have them. Only the background contribution changes: from the app blue to the deeper Nightly
background `#232c67`. There is no letter badge, crescent or other mark; the app and the Launcher
name the channel in text.

`packaging/nightly-icons.py` derives the four files from the committed stable renders (the `.ico`
frames, the `.icns` slots, the 256 px hicolor render and the padded 512 px macOS master) and
records their hashes in [`nightly-provenance.json`](nightly-provenance.json). `--check` re-derives
them and compares. The three smallest macOS slots (16, 32 and 64 px) are box-filtered from the
padded master; every other frame is the same size as the stable frame it comes from, so nothing is
upscaled. The stable files are not modified.
