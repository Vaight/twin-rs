# <p align="center">TWIN</p>
<p align="center">(T)erminal (WIN)dows &nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp; <b>Prototype 0.0.4</b> &nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp; NO-AI  &nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp; Vaight</p><hr>

### General Info...

TWIN in a terminal based desktop environment / window manager for my homelab server. I started this project to learn a little bit of the rust programming language and to create something cool and unique.

Currently this project is only a prototype designed to work on my linux system. I currently have no plans to port this to other platforms for the time being, as this is a simple hobby project. (however i did discover the crossterm crate so it MIGHT work on windows/mac but idk yet)

An AI agent will never touch this repo under any circumstances, reguardless of how terrible my code may be, hence the NO-AI tag in my little header thing above.

I think for my next pass i'm gonna do some documentation since I'll probably start to forget what everything does. might also be a good idea to standardize names and stuff too but we'll get there later.

And yeah, the code runs a looooot better with the line buffer for drawing frames and crossterm. It could probably still use work to not be a pain later on. I did try and be smart with the colors and not use a recolor for each character using options but i think having two buffers and only changing what's different would be really good for performance, but i couldnt care less rn

### Installation...

To build this project you must have rust installed. run `cargo build` then `cargo run` to load the prototype and grab deps.

###  Usage

As of right now, these are working:
- character rendering engine
- rgb color support (for terminals that can show it)
- title bar dragging
- drag resizing from bottom right
- correct window ordering with an iterative approach
    - (the z ordering of windows is determined by their order in the list, which is updated based on click priority)
- ESC to close instead of CTRL+C force quit
- basic api prototype, with `/api/status`, `/api/tick`, and `/api/winct` to grab values from runtime
- actually made the renderer and window manager thread safe instead of just implementing it in main
- added simple taskbar that shows window groups and shows uuids on hover. also added a new dummy window to demonstrate it
<br><br>

...And these don't work yet:

- windows don't actually do anything yet :(
- everything is memory only, no sessions or anything
- wallpaper functionality was removed so now it's just a black bg