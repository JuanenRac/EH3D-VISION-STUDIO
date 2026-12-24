# Threat model - EH3D-VISION-STUDIO

This note says what the program protects, who or what it does not trust, where an attacker or a mistake could enter, what stops it and what is left open. It is written from the code of the repository. Everything the program does with a camera is a simulation: the pictures are files drawn by the tests, and the backends of live cameras (Windows, V4L2, libcamera, and the `nokhwa` crate) have not run on a real camera. No result has been compared with photographs of real boards.

The program looks at a picture and reports where things are in it; it moves nothing and decides nothing about a machine. What it protects is the **honesty of its results** and the computer of the person who opens a picture, a frame or a table that somebody else made.

## What is protected

* The people and the machines that use a result: a mark that is not there, a fit that does not hold, a part judged right on a picture that was not looked at must not come out as a clean answer. A check that was not passed says so in its exit code (2).
* The files of the person: a result or a straightened picture is written to a new file and never over the original; a file that is replaced is replaced whole.
* The memory and the time of the computer: a hostile picture, frame, table or answer on the network must not make the program allocate or work without end.
* The page that carries a report: what a file says is escaped before it is put into the HTML.

## What is not trusted

* Every picture (PGM, PNG), every frame of a camera (including motion JPEG), every file of points and table of packages, every file the program reads back (a trained mark, a calibration), whoever made them. They are data, size-limited and parsed with errors, never executed.
* The camera itself: a black, frozen, lost or cut frame is a finding or an error with a code, not a picture to be believed.
* The answers to a search for the server on the local network: anything on the network may answer.
* The configuration file (`vision.cfg`) and every value of it: each is checked against its range.
* The answers of the EH3D server.

## Entry points

1. **Pictures.** Read from bytes only within `max_file_mib` of the configuration (64 MiB by default); at most one byte past the limit is ever read, also when the file grows while it is read (`read_limited` in `src/limit.rs`). The reader of PGM and PNG pictures is in EH3D-COMMON (`eh3d-image`): each side from 1 to 20 000 pixels and at most 25 000 000 pixels in all, with the product checked so that it cannot overflow.
2. **Frames of motion JPEG** (`src/mjpeg.rs`). Every frame is hostile until read: the size of the file (16 MiB by default, 1 KiB to 256 MiB by setting), the number of pixels (at most 25 000 000) and the tables are checked before anything is made from them; a frame that is cut, has a marker where none can be, a table that cannot be, a code that is not in its table or an absurd size is an error with a code that does not change (`jpeg_truncated`, `jpeg_bad_marker`, `jpeg_bad_table`, `jpeg_bad_size`, `jpeg_bad_data`), and a kind of JPEG that is not read (progressive, arithmetic, 12 bits, four components) is `jpeg_unsupported`, not a guess. The picture is given only when the frame ends with its end marker.
3. **Tables and files of points.** Read with the same size limit as text (`read_text_limited`); the tables of packages hold at most 10 000 packages (`src/inspect.rs`), a footprint at most 5000 pads (`src/footprint.rs`), a pairing of a board 24 design and 48 measured points with coordinates inside 1 000 000 mm (`src/turnpair.rs`), a row of pads at most 2000 marks (`src/scale.rs`), a board of squares at most 4000 squares (`src/board.rs`).
4. **The amount of work a picture can ask for.** The search by correlation is limited in work and in the size of the mark (`MAX_WORK`, `MAX_DIAMETER` in `src/correlate.rs`), the training of a mark in the number of samples, the side and the work (`src/train.rs`), the comparison of two pictures in the number of regions (`src/diff.rs`, `src/reference.rs`), the window of the flattening of the light (`src/flatten.rs`), the edge in the samples (`src/edge.rs`) and the number of spots of a ChArUco card (`src/charuco/detect.rs`).
5. **The camera** (`src/capture/`). One interface for the simulated camera, a folder of pictures that plays back as a camera and says `simulator` (at most 10 000 files of at most 64 MiB each, all of the same size, `src/capture/files.rs`), and thin backends for live cameras built only with their own feature (`v4l2`, `mfoundation`, `libcamera`, `nokhwa`; all off by default). Unsafe code is forbidden in the whole crate except in those backends, where it sits in the files of the backends and is denied elsewhere (`src/lib.rs`). A camera is named by a key that is checked on reading (no `@`, `:` or space inside a part), and when two cameras cannot be told apart the answer is "more than one", never a guess. The load of a USB bus is checked against a budget before frames are asked for (`src/capture/budget.rs`).
6. **The search for the server on the network.** Off (`server_mdns = off`); with the feature `mdns` and the setting on, each answer is turned into a candidate only when it is a well formed `host:port` (with `https://` in front for a server that announces HTTPS) of at most 255 bytes, on the local network (loopback, private, link-local, or a name that ends in `.local`) unless the settings allow more, once, and at most 512 answers are looked at, with a list cut to at most 64 candidates and a wait of at most 10 s. A candidate is only something for a person to choose: nothing there connects to it (`src/discovery.rs`).
7. **The output.** A result, a report or a picture is written to a file that does not exist; an existing file is replaced only with `--replace`, and not when it is a link; a replaced file is written whole to a temporary file of its own name for each process and call, made new, and renamed over (`write_bytes` in `src/limit.rs`). A new file that cannot be written whole is taken away again. The window writes pictures in the same way and its picture mode bounds the size (up to 8192 pixels a side) and the wait (`src/shot.rs`).
8. **The reports.** A report as one page that stands alone escapes every text that comes from a file or a user, and carries a content security policy with `default-src 'none'` (`src/report.rs`). The marks drawn on a report are at most 200.
9. **The link to the EH3D server.** Off until the address is set; it uses the client of EH3D-COMMON (ranges for the timeout, the retries and the size of an answer; a `POST` is never sent twice). The token is never printed. A result for the server (`src/convention.rs`) has a fixed schema, a side of at most 20 000 pixels, at most 1000 findings and says its evidence (`picture` by default, since the program cannot know that a file came from a camera).

## Controls that stand

* Fail loud: every refusal carries a code that does not change, and a check that was not passed ends with exit code 1.
* Every limit above is a constant or a key of the configuration with a range; the optional parts that reach outside the computer (the camera backends, the search on the network, the link to the server) are off by default and behind a feature or a setting.
* Damaged and random input with a fixed seed: frames of motion JPEG (`tests/mjpeg.rs`), damaged pictures and tables (`tests/fuzz.rs`), the live camera, the readers of frame formats, the calibration file and the alignment of a board (`tests/fuzz_capture.rs`, `tests/fuzz_camera.rs`), the check of the light, the search for the holes of a tape and the card of calibration (`tests/lightfuzz.rs`); the size limit in `tests/read_limit.rs`; the answers of a hostile network, with a flood and hostile text, in `tests/discovery.rs`.

## What is left open

* **No live camera has run.** The backends of live cameras are skeletons or have only been compiled; the evidence of a frame from them is not `camera`. Their unsafe edge (calls to the system, to `libcamera` through a shim) has had no review and has not run.
* **No real board or part.** The marks, the scale, the lens fit, the alignment and the judging of parts have been tried on pictures drawn by the tests; no comparison with photographs of real boards exists. A fit that comes out is not a verified alignment, and a verdict on a part is a verdict on a picture.
* **The configuration file is searched** in the folder the program is started in and beside the program, when the variable `EH3D_VISION_CONFIG` is not set (`Config::find_file` in `src/config.rs`). A folder that someone else filled with a `vision.cfg` changes the defaults of a run started in it (every value is still checked against its range; the file is read with a limit of 64 KiB).
* **A race on `--replace`.** The check that the target is not a link is made before the write, not at the moment of the rename, so a link put there in between is not noticed.
* **`evidence`.** A result says `picture` unless it is told otherwise; the program cannot know that a file came from a camera, so a person or a script that says `camera` is believed.
* **The readers live in another repository** (the PGM and PNG reader and the client of the server are in EH3D-COMMON); a flaw there is not changed from here.
* **Time.** The limits bound memory and the work of the searches, but no clock stops a long search on a large picture.
* **Not reviewed independently:** the whole program has had no review by anybody outside the project. Not reviewed at all: the window as drawn on a screen, the real resolver of the network, the server routes beyond the calls the program makes.

## Not a boundary

The program is a tool on the computer of the person who runs it. It does not defend against someone who already has that account, the configuration file or the camera: those people can do what the person can. The protection is against a wrong or damaged file, a wrong number and a wrong click.
