These are the first runs, made with the machine as configured: NVIDIA's user-space EGL vendor
and Vulkan driver installed with no NVIDIA card, and loaded by every app except Ljós, which
leaves them out of itself. Every other number in this file comes from the later runs with the same
driver environment for all. They are kept because they show what an app built with these
toolkits meets on such a machine. Users of hybrid-graphics laptops and of distributions that
install NVIDIA's packages by default can have this setup.

**These runs are not a clean comparison with the fair ones.** They were made at a much higher
load (load averages 6.6–90 without a GPU and 1.0–41 on the GPU, against 0.8–30 and 1.0–5.0
for the fair runs). Ljós's environment was the same in both sets, so its column is the control.
Between the two sets, its first frame moved by +47 ms without a GPU and +154 ms on the GPU, and
its list shown by +125 ms without a GPU and −1 ms on it. A difference of that size between the two sets says nothing about
drivers.

- **egui, Iced and gpui lose seconds to NVIDIA's Vulkan driver.** egui's and Iced's first frames
  are 3.0–4.5 s here (medians, both sets), against 76–741 ms in the fair runs. gpui's are about
  1 s against 187–319 ms. Single runs reached 13.6 s (Iced on the GPU). That is far beyond what
  load explains, and the cause was checked directly. In the GPU sandbox, egui and Iced with only
  NVIDIA's Vulkan driver left out (its EGL vendor still loaded) showed their list in 94–138 ms
  (3 runs each, `results/native-shown-gpu-nonvidia.json`), where as configured they took 2.9 s.
  These three start a Vulkan instance (wgpu for egui and Iced; gpui's own renderer), and the
  Vulkan loader loads every installed driver for it.
- **Qt Quick, Slint and Flutter start later too, by less, and here drivers and load are not
  separated.**
  Without a GPU they were 430–750 ms later than in the fair runs, against Ljós's 47 ms. On the GPU
  they were 167–225 ms later, against Ljós's 154 ms, which is about the same as the control.
- **Every app that loads NVIDIA's drivers holds more memory.** Memory depends far less on load,
  and Ljós's anon PSS did not move between the sets (+1 MiB, 0 MiB). The others' anon PSS after
  start was 6–9 MiB higher as configured (Flutter 17 MiB without a GPU). That is the price of the
  extra drivers in each process.
- **What it means for the comparison.** On a machine set up like this one, a Ljós app does not
  pay for NVIDIA's drivers. An egui, Iced or gpui app takes seconds unless the
  user or the app leaves NVIDIA's Vulkan driver out. Doing so is one environment variable
  (`VK_LOADER_DRIVERS_DISABLE=*nvidia*`), but none of the other toolkits sets it. Ljós sets it, and leaves
  NVIDIA's EGL vendor out, itself when no NVIDIA kernel driver is loaded and the user has not chosen
  drivers (`crates/ljos_shell/src/drivers.rs`).
