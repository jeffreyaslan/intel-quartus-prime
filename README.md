<h1 align="center">Intel Quartus Prime - FPGA Design Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2ea44f?style=flat&labelColor=555" alt="Release 2026"></p>

<p align="center"><i>Intel Quartus Prime - FPGA synthesis, place-and-route, timing analysis, Cyclone Arria Stratix</i></p>

<p align="center"><img src="./assets/cover.png" alt="Intel Quartus Prime on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Open Install Guide</h2>

<p align="center">
  <a href="https://jeffreyaslan.github.io/intel-quartus-prime/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Intel Quartus Prime
​
Intel Quartus Prime is Intel's FPGA design software, covering synthesis, place-and-route, and timing analysis. It targets Cyclone, Arria, and Stratix device families and runs as a native Windows desktop application for HDL-based development.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1809+) | Windows 11 64-bit |
| CPU | Quad-core x64, 2.0 GHz | 8-core x64, 3.0 GHz+ |
| RAM | 8 GB | 32 GB or more |
| GPU or network | 1280x1024 display | 1920x1080 display, Ethernet NIC |
| Storage | 25 GB free | 100 GB SSD |
| Device support | One device family installed | Full device family pack installed |

## Recipes

### Recipe 1: Create a new project for a Cyclone V target

Start a fresh project and pin the device before adding any source.

1. Open **File > New Project Wizard** and choose a working directory.
2. Name the project, then set **Top-level entity** to match your top module.
3. In **Device** page, select **Cyclone V** family and a specific part number.
4. Pick **Empty project** and finish; add HDL files via **Project > Add/Remove Files**.

**Gotcha:** The top-level entity name is case-sensitive and must match the module declaration exactly or synthesis fails immediately.

### Recipe 2: Assign pins with the Pin Planner

Map top-level ports to physical FPGA pins before compiling.

1. Run **Processing > Start > Start Analysis & Elaboration** so Quartus sees the ports.
2. Open **Assignments > Pin Planner**.
3. Enter location values in the **Location** column for each port.
4. Save and close; assignments land in the `.qsf` file.

**Gotcha:** Pin locations are device-specific, so copying a `.qsf` from a different part number produces fitter errors on legal-looking pins.

### Recipe 3: Run a full compile and read the fitter report

Synthesize, fit, and assemble the design in one pass.

1. Click **Processing > Start Compilation** (Ctrl+L).
2. Wait for the flow to reach 100 percent in the Tasks pane.
3. Open **Processing > Compilation Report**.
4. Check **Fitter > Resource Section** for logic and memory usage.

**Gotcha:** A green compile does not mean timing is met; always open **Timing Analyzer > Summary** and check the slack values.
​
### Recipe 4: Constrain a clock and close timing

Add an SDC constraint so the TimeQuest analyzer evaluates the clock correctly.

1. Open **File > New > Synopsys Design Constraints File**.
2. Add `create_clock -name clk -period 20.000 [get_ports clk]`.
3. Save as `timing.sdc` and add it under **Assignments > Settings > Timing**.
4. Recompile and open **Tools > Timing Analyzer** to inspect slack.

**Gotcha:** SDC files are applied in alphabetical order, so a second constraints file can silently override clock definitions from the first.

### Recipe 5: Program the board over USB-Blaster
​
Download the generated `.sof` to a configured device.

1. Connect the USB-Blaster and confirm it in **Tools > Programmer**.
2. Click **Hardware Setup** and select the USB-Blaster cable.
3. Add the `.sof` from the `output_files` folder via **Add File**.
4. Tick **Program/Configure** and press **Start**.

**Gotcha:** JTAG and Active Serial modes use different configuration files, so a `.sof` will not work in Active Serial mode where a `.pof` is required.

### Recipe 6: Convert a design to a programming file for production

Generate a `.pof` for configuration device flashing.

1. Open **File > Convert Programming Files**.
2. Set **Programming file type** to **Programmer Object File (.pof)**.
3. Choose the configuration device that matches the board.
4. Add the `.sof` as input and click **Generate**.

**Gotcha:** The configuration device selection must match the physical EPCS or EPCQ part on the board, otherwise flashing succeeds but the FPGA never configures.

## FAQ

### How do I add a device family that is missing from the Device page?

Run the Quartus Prime installer again and select the additional device support, or install the standalone device package for the target family. Restart Quartus afterward so the Device page refreshes.

### Why does the fitter report unrouted paths after a successful synthesis?

Unrouted paths usually mean pin assignments conflict with legal locations or the design exceeds the target device resources. Open the Fitter messages, correct the offending assignments, and rerun the fitter.

### Can I open a project created in an older Quartus version?

Older project files can be opened, but Quartus will prompt to upgrade the database format. Back up the project directory first because the upgrade is one-way and cannot be reverted.

### How do I view signal waveforms after simulation?

Launch the ModelSim or Questa simulator from **Tools > Run Simulation Tool > RTL Simulation**, then add signals to the Wave window. Ensure the testbench is set as the simulation top-level entity.

## Notes
​
Intel, Quartus, Cyclone, Arria, and Stratix are trademarks of Intel Corporation. Windows is a trademark of Microsoft Corporation. Feature names, device support, and file formats referenced here belong to their respective owners and may change between releases.

<!-- m:af279deaf2 -->

