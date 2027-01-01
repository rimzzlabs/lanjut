# Decisions

This document lists the decisions about Lanjut that the code cannot explain by itself, for developers. Each entry says what was decided, why, and what was rejected. The newest entry is first.

## 2027-01-02: The desktop app reads and writes HTML on the Linux clipboard beside GPUI

**Decision.** GPUI 0.3.0 has only plain text and pictures on the Linux clipboard. The desktop app adds `text/html` by itself, in `linux/clipboard/`:

- A copy in Wayland goes through the connection of GPUI, with a queue of events of its own.
- A paste in Wayland asks a new data device. GNOME tells a new device nothing, so there the app reads the clipboard that GNOME gives to X11 programs.
- In X11, a copy with format has a window and a connection of its own, and so has each paste.

`wayland-client` and `x11rb` are now direct dependencies. GPUI has both already, in the same versions.

**Why.**

- In Wayland, only the program with the keyboard can use the clipboard, and the compositor knows a program by its connection.
- GPUI keeps its plain text, its pictures, and the dropped files. If a step of ours fails, the plain text of GPUI is there.

**What follows.**

- There is one unsafe call: libwayland takes a guest on a connection by its pointer only. The guest ends before GPUI closes the connection.
- The data of other programs has limits: 4 MB, 1 second for the HTML, and 2 seconds for the first sign of the other program. The reads run beside the window.
- In GNOME on Wayland without Xwayland, a paste has no format.
- After the app closes, GNOME keeps the plain words of the last copy, and not the HTML.

**Rejected.**

- A second connection in Wayland: the compositor gives it no clipboard, because it has no window with the keyboard.
- A data device that stays: GNOME tells only one device of a program about the clipboard, so GPUI then hears nothing.
- A data-control protocol: GNOME 50 does not offer one.
- A patch or a fork of GPUI: each new version of GPUI needs it again.
- A program such as `wl-copy`: each package then needs it too, and it needs a window of its own in GNOME to get the keyboard.

## 2027-01-02: The desktop app draws its own window frame on Linux

**Decision.** On Linux only, the desktop app asks for a client frame (`WindowDecorations::Client`). The app then draws the shadow, the edge, the title strip, and the three buttons. If the system keeps its own frame, the app draws no buttons.

**Why.**

- GNOME on Wayland draws no frame for an app. Without a client frame, the window has no working buttons there.
- On X11, the frame of the system came on top of the strip of the app, so a person saw two title bars.
- The strip is part of the design on Windows and macOS. With a client frame, the app looks the same on the three systems.

**What follows.**

- The shadow is inside the window of GPUI. Each part that needs the room of the page asks `visible.rs`, not `viewport_size()`.
- The saved place is the page without its shadow, and `shadow` says if the app drew one. So the size does not grow at each start.
- A window that is maximized, or that stands at an edge of the screen, keeps its last free place.

**Rejected.**

- The frame of the system: GNOME on Wayland has none, and on X11 two title bars show.
- No strip on Linux, with the frame of the system on X11 only: the app then has two layouts on one system, and GNOME on Wayland still needs the strip.
- To save the size with its shadow: the page then changes its size when the system changes the frame.
- To guess at each start if a shadow comes, and to correct the size later: the window would jump in front of the person. One such correction stays, for X11 only, where GNOME can add the shadow to the size by itself.
