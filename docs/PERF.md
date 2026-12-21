# Performance

Measured on Windows 11, 1920x1080, release build, over 5 to 30 idle seconds with the crosshair
showing. CPU is from `QueryProcessCycleTime`, because Windows'
tick-based CPU counters can't measure work this small.

| | v0.1 | Now | After closing the editor | Editor open |
|---|---|---|---|---|
| Idle CPU, share of one core | 1.655% | 0.001% or less | 0.005% or less | 1.7% |
| Working set | 46.1 MB | 15.7 MB | 7.7 MB | 57 MB |
| Private bytes | 64.6 MB | 5.9 MB | 12.7 MB | 73 MB |
| Threads | 34 | 7 | 9 | 37 |

The crosshair was a picture. Once drawn, it costs no more than lines do.

The crosshair shows 25 to 37 ms after RustAim starts. The first time took 186 ms, because Windows has to read the exe from
the disk first.

The exe is 12.8 MB (v0.1: 8.31 MB). The editor, its text input and the picture formats added 4 MB; the full
`gpui-component` crate would have made it 16.9 MB, so the editor uses only `gpui-base`.

A preset for each game costs nothing while you play: Windows tells RustAim when another window comes to
the front, and only then it looks up the program's name.

A crosshair that moves is drawn up to 64 times a second, and only while it moves. At 30 rounds a minute
and the default size that took 0.3 to 0.4% of a core for a pulse, 0.7 to 1.3% for all colors and 1.4 to 1.9% for spinning, without more memory.

Reacting to mouse buttons, for aiming or for spreading while you fire, is off by default, because Windows
then reports every mouse movement too. With a mouse moving at 1000 Hz it costs about 0.4% of a core. A
thread collects the reports 64 times a second at most, instead of waking for each one.

## Why the overlay is not a GPUI window

While GPUI 0.3 is in windowed mode, its `VSyncProvider` thread waits for every screen
refresh and invalidates every window, even if nothing changed. `inactive_frame_interval`
only skips the drawing, not the wakeups. GPUI also keeps a Direct3D device alive.

So the overlay is a plain layered window (`UpdateLayeredWindow`). Windows keeps its pixels
and composites them without waking RustAim. GPUI starts headless, which only runs the
message loop, and `App::request_windowing` switches it to windowed mode while the editor
is open.

The DLLs that only the editor needs, such as Direct3D, load when it first opens. That saves 0.7 MB,
and RustAim never loads a DLL from its own folder.
