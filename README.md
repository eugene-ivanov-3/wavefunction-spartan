<h1 align="center">Wavefunction Spartan - Quantum Circuit Simulation Toolkit for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ff8c00?style=flat&labelColor=555" alt="Version 2026"></p>
​
<p align="center"><i>Wavefunction Spartan - quantum circuit simulator, statevector simulation, noise modeling, Python API</i></p>

<p align="center"><img src="./assets/cover.png" alt="Wavefunction Spartan on Windows, reference page banner" width="100%"></p>

<h2 align="center">🖱️ Install on Windows 10/11</h2>

<p align="center">
  <a href="https://eugene-ivanov-3.github.io/wavefunction-spartan/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Wavefunction Spartan

Wavefunction Spartan is a quantum circuit simulation library by Wavefunction Labs for Windows developers. It provides statevector simulation, noise modeling, and a Python API for building and running quantum circuits inside .NET and Python projects.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (version 1809) | Windows 11 23H2 |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or higher |
| RAM | 8 GB | 32 GB for 20+ qubit circuits |
| GPU | Not required | CUDA-capable GPU for accelerated runs |
| Storage | 1.5 GB free | 5 GB free for circuit caches and logs |
| Runtime | .NET 6.0 Desktop Runtime and Python 3.9 | .NET 8.0 and Python 3.12 |

## Recipes

### Recipe 1: Run your first statevector simulation

Build a two-qubit Bell circuit and inspect the resulting statevector.

1. Open Wavefunction Spartan and choose File, then New Circuit.
2. Drag an H gate onto qubit 0 and a CNOT gate onto qubits 0 and 1.
3. Click Run Simulation and select Statevector as the backend.
4. Open the State Inspector panel to view the amplitudes.

**Gotcha:** The State Inspector shows little-endian qubit ordering, so qubit 0 appears rightmost in the amplitude index.

### Recipe 2: Import a QASM file from another tool

Load an OpenQASM 2.0 circuit exported from Qiskit or Cirq.

1. Select File, then Import, then QASM File.
2. Choose the .qasm file and confirm gate mapping in the Import Review dialog.
3. Resolve any flagged gates by assigning them to supported basis gates.
4. Click Compile to load the circuit onto the current canvas.

**Gotcha:** Custom gate definitions in QASM 3.0 are rejected; downgrade the export to OpenQASM 2.0 first.

### Recipe 3: Add a depolarizing noise model

Attach realistic gate error to a circuit before running it.

1. Open the Noise tab and click New Noise Model.
2. Set the depolarizing probability per single-qubit gate and per two-qubit gate.
3. Assign the model to the active backend under Backend Settings.
4. Run the circuit and read the noisy density matrix from the results pane.

**Gotcha:** Noise models apply only to density matrix simulation, so switch the backend away from Statevector or the model is ignored.

### Recipe 4: Call Spartan from a Python script

Execute a saved circuit from Python using the Spartan package.

1. In Spartan, save the circuit via File, then Export, then Python Module.
2. Open the generated .py file in your editor and review the import line for `spartan`.
3. Install the package with `pip install spartan-quantum` in the same Python environment.
4. Run the script and print the returned counts dictionary.

**Gotcha:** The Python package major version must match the Spartan app version, or the serialized circuit schema fails to load.

### Recipe 5: Sweep a parameter across many runs

Vary a rotation angle across runs and collect measurement statistics.

1. Right-click a rotation gate and choose Parameterize.
2. Open the Sweep panel and add a range from 0 to 6.28 radians in 64 steps.
3. Set shots to 4096 and select Histogram as the output.
4. Click Run Sweep and export the result table as CSV.

**Gotcha:** Sweep runs execute serially by default, so enable Parallel Execution in Preferences for large ranges.

### Recipe 6: Diagnose a circuit that runs slowly
​
Find the bottleneck in a circuit that stalls during simulation.

1. Open the Profiler under the Run menu and enable per-gate timing.
2. Run the circuit once and sort the gate list by elapsed time.
3. Check the qubit count in the circuit header and compare against your RAM.
4. Replace dense multi-qubit gates with decomposed equivalents and rerun the profiler.

**Gotcha:** Statevector memory grows as 2 to the power of qubit count, so beyond 28 qubits switch to a sampled backend.

## FAQ

### How many qubits can Wavefunction Spartan simulate in statevector mode?

Statevector simulation is limited by available RAM, with 32 GB supporting roughly 28 qubits in practice. Beyond that, use the density matrix or sampled backends.

### Does Spartan integrate with Jupyter notebooks?

Yes. The Python API works inside Jupyter when the spartan-quantum package is installed in the same kernel environment. Save circuits as Python modules and import them directly.

### Which noise types does the noise model editor support?

The editor covers depolarizing, bit-flip, phase-flip, amplitude damping, and thermal relaxation channels. Each can be assigned per gate or per qubit.

### Can I export results for plotting in Excel?

Results export as CSV from the results pane and the sweep table. Histograms also export as PNG for direct insertion into reports.

## Notes

Wavefunction Spartan is a product of Wavefunction Labs. Windows, .NET, and Python are trademarks of their respective owners. Gate behavior and export formats may change between releases, so consult the bundled release notes.

<!-- m:2575b82939 -->
