# FeatherSlide

[![Discord](https://img.shields.io/badge/Discord-Maragon.Dev-5865F2?logo=discord&logoColor=white)](https://discord.gg/b4Epb4eSSH)

**Presentations for the FeatherWorks suite, written in Rust with a native
interface on [pelicano](https://github.com/feather-works/pelicano)** — light,
fast and without WebKit. Opens `.pptx` and `.odp`, saves to its own `.fsdz`
format and runs entirely on your machine.

> **Status:** in active development, with about **40% of the features** in the
> inventory done.

---

## What it does

| Area | Highlights |
|---|---|
| **Slides** | slide and element editing with undo, layouts with drawn backgrounds, formatted text |
| **Presenting** | full screen, presenter view on a second screen, multi-line speaker notes, reading mode in a window, rehearse timings |
| **Shapes** | shape catalog, icons, SmartArt, WordArt and flowcharts built right on the slide (a + under a step adds the next one, the one beside it a decision; long ones continue in a second column), shapes flip horizontally or vertically (Arrange ▸ Flip), through the shared [`feather-shapes`](https://github.com/feather-works/feather-shapes) engine |
| **Charts and tables** | charts through [`feather-charts`](https://github.com/feather-works/feather-charts), tables with editable structure, chart export as SVG |
| **Files** | opens `.pptx` and `.odp` at their own slide size and with their embedded fonts; saves `.fsdz`; exports `.pptx` (slides, embedded fonts, text, shapes, connectors (straight arrows stay attached to their shapes in PowerPoint) and freehand paths, photos, tables, native charts, notes, comments), PDF and image. Slide comments (with author and date) come in from `.pptx` — including PowerPoint 365 replies — and `.odp`. Autosave and recovery points are written off the window thread |
| **Spelling** | Hunspell dictionaries read from disk, all local |
| **Languages** | interface, messages and F1 help in Portuguese (Brazil), English and Spanish; follows the system language or the choice in Settings ▸ Appearance |
| **Feedback** | Files ▸ Send feedback… opens a draft in your email or on GitHub; nothing is sent by the app itself |
| **Local AI** | MCP server (`featherslide-mcp`) so an AI can view, edit and create presentations, over stdio or live in the open app |

Full inventory: [`docs/INVENTARIO-FUNCIONALIDADES.md`](docs/INVENTARIO-FUNCIONALIDADES.md) ·
verification evidence: [`docs/VERIFICACAO-FUNCIONALIDADES.md`](docs/VERIFICACAO-FUNCIONALIDADES.md).

## New in 0.6.1

- **Undo uses far less memory:** 5 MB instead of 356 MB in a large presentation.
- **Small windows:** the ribbon has no scroll bar (a group that does not fit becomes a button that opens it below), and panels, menus and galleries fit in short windows.
- **AI agent (MCP):** a mistake no longer leaves a stray element on the slide, and it refuses to save a `.pptx` that would not open.
- **Notes** take several lines, dates follow the computer's clock, and *File ▸ Send feedback…* opens a draft (nothing is sent by itself).

## New in 0.6.0

- **Flowcharts on the slide.** Insert ▸ Flowchart; the + buttons around a selected step add the
  next step or a decision; right-click a step to turn the chart, select all of it or loop back.
- **Type faster.** Autoformat as you type (bullets, dashes, arrows, curly quotes), Enter continues a
  list, Tab changes its level, Shift+Enter breaks a line, drop a picture on the window to insert it.
- **Flip shapes** (Arrange ▸ Flip), **Replace font** (Design ▸ Replace font) and every installed font
  in the font lists.
- **Check accessibility** (Review ▸ Accessibility): pictures without alt text, slides without a title
  and low-contrast text; click one to go to it.
- **`.pptx`:** every animation keeps its effect and direction, flowchart arrows stay attached to their
  shapes, comments (with replies) and embedded fonts travel with the file, the footer's slide number
  and date are live fields.
- **`.odp`:** opens animations, charts, attached arrows, comments and the real fonts, sizes, bold,
  italic and colors of the text.
- **AI agent (MCP):** checks its input and reports mistakes, fills tables and charts, inserts pictures
  from a file and opens `.pptx`/`.odp`.

## The `.fsdz` format

A ZIP container with the presentation as Arrow tables (`data/*.arrow`) and the images
and fonts under `assets/`. No JSON inside. Each save keeps the previous version in
`.<name>.versoes/` next to the file (the 20 most recent).

## Layout

| Crate | Role |
|---|---|
| [`featherslide`](crates/featherslide) | the app: native interface on pelicano and [`feather-ui`](https://github.com/feather-works/feather-ui) |
| [`featherslide-core`](crates/featherslide-core) | the presentation (slides and elements), editing with undo and the frame of each slide |
| [`featherslide-io`](crates/featherslide-io) | `.fsdz`, `.pptx` and `.odp` reading, PDF and image |
| [`featherslide-tabelas`](crates/featherslide-tabelas) | table editing through the shared `feather-tables` engine |
| [`featherslide-ortografia`](crates/featherslide-ortografia) | Hunspell spell checking |
| [`featherslide-mcp`](crates/featherslide-mcp) | MCP server for a local AI |

## Build

The suite libraries come from GitHub by tag or revision; the repository builds on its own.

```sh
cd crates/featherslide
cargo run --release
```

Installers (`.deb`, `.tar.gz` and Windows): `pacote/gerar.sh` (the Linux build runs in a Debian 12 container with podman or docker, so it works on Ubuntu 22.04+ and Debian 12+).

## Privacy

Everything runs locally. No presentation leaves the machine; there is no account,
login, telemetry or server.

## Documentation

- [Architecture](docs/ARQUITETURA.md)
- [Shape and text customization](docs/PERSONALIZACAO-FORMAS-TEXTO.md)
- [Task log](docs/REGISTRO-DE-TAREFAS.md) — delivery history up to the repository split

## License

[GPL-3.0](LICENSE). The Liberation fonts in `assets/fontes/` are under the SIL Open Font License.
