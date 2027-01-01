# EH3D-VISION-STUDIO: status

## Current state

EH3D-VISION-STUDIO is a working program on a computer: a library (`eh3d_vision_studio`), a command line (`eh3d-vision`) and a window (`eh3d-vision-gui`, built with `--features gui`). Every search, measure and check runs on pictures drawn by the tests; the live camera is a simulated one, with noise, wrong exposure, a dead or missing frame and a camera moved to another port. The suite of tests runs on Windows and Linux in the CI. The window has not been looked at on a screen, and no photograph of a real board has been used.

## Capabilities

The official state of each capability is in `REQUIREMENTS.md`. The register has 69 requirements: 54 implemented, 11 prototype, 4 planned and 0 validated. By progress: 54 done, 11 partial, 0 pending and 4 blocked. This page never states a state that `REQUIREMENTS.md` does not.

## Open questions

* Which backend of a live camera to run first on a real camera: the one of the `nokhwa` crate (feature `nokhwa`, compiled for Windows and Linux), Media Foundation, V4L2 or libcamera.
* Whether pairing for any turn (`pair_any_turn`, off by default) should become the default of `align` and of the loop.
* Whether the other results (`quality`, `offset`, `pads`, `diff`, `orientation`, `footprint`, `sharpmap` and `board`) should also take the convention of the `vision` plugin of the server, which today covers `fiducials`, `focus` and `blobs`.
* Whether part turns should be measured for parts that are not rectangles.

## What it needs from other repositories

* `EH3D-COMMON`: the image crate and the client of the server, as a sibling folder at the version named in the workflows.
* A live camera (the auxiliary node of the Bungard machine) and photographs of real boards.
* The `vision` plugin of the server, which exists: its convention is followed for `fiducials`, `focus` and `blobs`, and the program has never been run against the real server.

## Known technical debt and omitted tests

* The backends of live cameras are skeletons that have not been run on a real camera.
* Unless `pair_any_turn` (`align --any-turn`, `Env::any_turn` of the loop) is set, the loop pairs marks by place, so a board turned a lot or a mark missing is refused there (`align` on the command line pairs by place too, and by the order of the lines only with `--in-order`, and warns when the places say otherwise); a design that looks the same when turned is refused unless the turn allowed is narrowed.
* The panel of the window that trains a mark is tested as logic only; the dragging of the rectangles and what is painted have not been looked at, and a long search holds the window until it ends.
* The reader of motion JPEG frames reads the baseline and progressive kinds and was tried on frames made by a coder of the tests, never on frames of a camera; the card of dots was never printed and measured, and the check of the light and the search for the holes of a tape were tried on drawn pictures only.
* The turn of a part is measured as for a rectangle, so a part that is not a rectangle gets the turn of its long axis.
* The look for the server by mDNS has the resolver of the suite only when the program is built with the feature `mdns`; the list of candidates and its limits are tried with a scripted resolver and no real network was asked.
* The drawing of the window is not covered by tests; only its logic is, and no person has looked at it on a screen.
* Tests that need a real camera, a photograph or a screen are not written: the register names each as `planned:` with the test that will show it.
