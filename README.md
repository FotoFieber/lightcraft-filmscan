# LightCraft Film Scan

> [!IMPORTANT]
> **This is a modified LightCraft by FotoFieber, not an official release**, and it is not made or endorsed by the
> ArtCraft team. **LightCraft Film Scan is no longer released.** Most of what it was made for is now in LightCraft
> itself, so please use the official [LightCraft](https://github.com/storytold/lightcraft):
> [version 0.24.0](https://github.com/storytold/lightcraft/releases/tag/v0.24.0) and newer have Convert Negative, Crop to
> Frame and measuring a selection as one roll.

## What this repository is now

The `filmscan` branch follows LightCraft's `main` branch and adds a few things that are not in it. Where it makes sense,
we offer them to LightCraft as pull requests; we can't promise that or when they will be accepted.

For film scans, in the Convert Negative panel:

- **Crop to Frame** has a fourth method, **Film edge**, for film scanned with a camera. It also reads the film base on the
  frame's border.
- **Crop Selection to Frame** crops every selected scan to its own frame.
- **Measure Selection as a Roll** measures each frame relative to its own film base, when the Film edge method found it.
- **Even Out Exposure** corrects the frames of a roll that come out much too bright or too dark.

Beyond film scans:

- Videos can be imported and exported as they are. They can't be played or edited.
- The import review remembers its destination.
- A lens profile chosen by hand is remembered for the same camera and lens.

[Convert Negative](docs/convert-negative.md) describes the film part. There are no downloads of this state: it has to be
built from source, as [LightCraft's README](https://github.com/storytold/lightcraft#readme) describes. Use it at your own
risk, without any warranty, and back up your library first.

## If you use the last release

[v0.23.0-filmscan.4](https://github.com/FotoFieber/lightcraft-filmscan/releases/tag/v0.23.0-filmscan.4) is the last build
and stays available, without updates or fixes. Its source is under the tag of the same name.

Before you switch to the official LightCraft, back up your library. The last build's catalog has format 27. LightCraft
0.23.0 can't open it; LightCraft 0.24.0 has the newer format 30, and a library upgraded to it can't go back. We have not
tested this step with the official program. The last build keeps its library in its own folder
(`LightCraft Film Scan Library`), which the official program does not open by itself.

## Problems and ideas

If something also happens in the official version, please report it in
[LightCraft's issues](https://github.com/storytold/lightcraft/issues), otherwise in
[this fork's](https://github.com/FotoFieber/lightcraft-filmscan/issues).

## Credits and licence

LightCraft is made by the ArtCraft team and the LightCraft contributors. Convert Negative is the work of
[@smyrgeorge](https://github.com/smyrgeorge), whose conversion maths come from
[Film Lab](https://github.com/smyrgeorge/film-lab), of [@manueldeprada](https://github.com/manueldeprada) and of other
contributors. Video import builds on [#2822](https://github.com/storytold/lightcraft/pull/2822) by
[@d-rouge](https://github.com/d-rouge), and the remembered import destination on
[#4034](https://github.com/storytold/lightcraft/pull/4034) by [@mrfredman](https://github.com/mrfredman). The earlier roll mode and film base search of this fork took ideas (not code) from
[#3623](https://github.com/storytold/lightcraft/pull/3623) by [@mcalapurge](https://github.com/mcalapurge).

The code is licensed as LightCraft is, under MIT or Apache 2.0 at your choice. As the ArtCraft brand terms ask of a
modified version, this page does not show the ArtCraft logos.
