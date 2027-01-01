# Decisions

This document lists the decisions about Lanjut that the code cannot explain by itself, for developers. Each entry says what was decided, why, and what was rejected. The newest entry is first.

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
