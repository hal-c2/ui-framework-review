"First frame" above is when the window maps, not when the inbox is on screen. This table times what a
person waits for. `harness/native/shown.py` starts each app in the same sandbox, with the same
environment `ljos bench` gives it (the driver environment included). It captures the list's region
of the window (the count header and the rows, x 230–600, y 60–760) with `grim` about every 16 ms
for 12 s. **List shown** is the first capture from which every later capture is the same as the
last: the list complete and still. Five rounds, the order rotated each round, so n = 5 here, not 7.
The probe's own captures cost CPU on the same machine, the same for every app. The last capture of
each app's first run is kept, and each shows the full list.

- **Ljós shows its list last.** Its window maps first of all (77 ms, 68–113), and its list is
  complete and still at 579 ms (547–611), 468–515 ms after the map in every run. In between, 14
  captures differ as the 10 000 records arrive a thousand per script turn. Every other app shows
  its list within 0–21 ms of the moment its window maps, in every run.
- **The others, shown:** egui 119 ms (109–137), Slint 151 ms (140–157), Iced 172 ms (164–190),
  gpui 195 ms (188–210), Qt Quick 309 ms (289–420), Flutter 313 ms (299–333). The ranges of Ljós
  and the rest do not overlap.
- **On the GPU** (the second table) the order is the same. Ljós's list is shown at 565 ms (552–654),
  453–485 ms after its window maps. The rest show theirs at 98–287 ms, within 0–22 ms of mapping:
  egui 98, Slint 120, Iced 134, gpui 205, Qt Quick 245, Flutter 287.
- So the "first frame" row's 140 ms for Ljós is an empty window. Read this table for startup.
  Where Ljós's half second goes (reading the file, parsing JSON in script, building 10 000 records,
  or yielding between turns) was not measured here.
