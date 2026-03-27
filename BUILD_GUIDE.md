# Build and Installation Guide

## Quick Start (Windows)

### Prerequisites
1. **Install Rust**
   ```bash
   # Download from https://rustup.rs/
   # Run the installer and follow prompts
   # Verify installation:
   rustc --version
   cargo --version
   ```

2. **Install Python** (if not already installed)
   ```bash
   # Download from https://www.python.org
   # Ensure Python 3.7+ is installed
   python --version
   ```

### Building the Project

#### Method 1: Using Direct Cargo Build (Recommended for Development)

```bash
# Navigate to project directory
cd "path\to\wdl_rs_parser"

# Run Rust tests
cargo test

# Build in release mode
cargo build --release

# The built library will be in target/release/
```

#### Method 2: Using Maturin (Recommended for Distribution)

```bash
# Install maturin
pip install maturin

# Build wheel
maturin build --release

# Install the wheel
pip install target/wheels/wdl_rs_parser-0.1.0-cp*.whl
```

#### Method 3: Development Installation

```bash
# Install in editable mode (requires setuptools with Rust extension support)
pip install -e .
```

### Verifying Installation

```python
# Test 1: Import check
python -c "import wdl_rs_parser; print('✓ Import successful')"

# Test 2: Run example
python examples/example_1_basic_parsing.py

# Test 3: Run all examples
python examples/example_1_basic_parsing.py
python examples/example_2_validation.py
python examples/example_3_analysis.py
python examples/example_4_complete_workflow.py
```

---

## Detailed Build Steps

### Step 1: Verify Rust Installation
```bash
rustc --version
# Expected: rustc 1.70.0 (or later)

cargo --version
# Expected: cargo 1.71.0 (or later)
```

### Step 2: Verify Python Installation
```bash
python --version
# Expected: Python 3.7+ (3.9+ recommended)

python -m pip --version
# Expected: pip X.X.X
```

### Step 3: Clone/Download Project
```bash
# If cloned from git:
git clone <repo-url>
cd wdl_rs_parser

# If downloaded as zip:
# Extract and navigate to directory
```

### Step 4: Install Build Dependencies
```bash
# Install maturin for building
pip install maturin

# (Optional) Install development tools
pip install pytest black mypy
```

### Step 5: Build and Test
```bash
# Run Rust tests
cargo test

# Build the extension
maturin build --release

# List generated wheels
ls target/wheels/
```

### Step 6: Install the Extension
```bash
# Install from built wheel
pip install target/wheels/wdl_rs_parser-0.1.0-cp*.whl

# Verify installation
python -c "import wdl_rs_parser; print(wdl_rs_parser.PyParser.parse)"
```

### Step 7: Run Examples
```bash
# Run all examples
python examples/example_1_basic_parsing.py
python examples/example_2_validation.py
python examples/example_3_analysis.py
python examples/example_4_complete_workflow.py
```

---

## Troubleshooting

### Issue: "cargo not found"
**Solution**: Rust not installed or not in PATH
```bash
# Reinstall Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs/ | sh
source $HOME/.cargo/env  # On macOS/Linux
# On Windows, the installer sets PATH automatically
```

### Issue: "python not found"
**Solution**: Python not in PATH
```bash
# Windows: Reinstall Python with "Add to PATH" option checked
# Or manually add Python directory to PATH environment variable
```

### Issue: "error: linker not found"
**Solution**: Missing C compiler
```bash
# Windows: Install Visual Studio Build Tools
# https://visualstudio.microsoft.com/visual-cpp-build-tools/
# Choose C++ build tools during installation
```

### Issue: "import wdl_rs_parser failed"
**Solution**: Extension not built correctly
```bash
# Clean build
cargo clean
maturin develop --release

# Or reinstall from wheel
pip uninstall wdl_rs_parser
maturin build --release
pip install target/wheels/wdl_rs_parser-0.1.0-cp*.whl
```

### Issue: "could not compile maturin"
**Solution**: Maturin version incompatibility
```bash
pip install --upgrade maturin
```

---

## Advanced Build Options

### Build with Specific Python Version
```bash
# Use specific Python interpreter
maturin build --python-executable /path/to/python3.9 --release
```

### Build Debug Version (Slower but better for debugging)
```bash
cargo build
maturin build --debug
```

### Build with Custom Optimization
```bash
# Very optimized build
RUSTFLAGS="-C opt-level=3 -C lto=fat" cargo build --release
```

---

## Performance Profiling

### Profile Build Time
```bash
# Show which crates take longest to compile
cargo build --release -j 1  # Single-threaded for clearer output
```

### Profile Runtime
```bash
# Using Python's timeit
python -c "
import wdl_rs_parser
import timeit

dsl = open('examples/example_4_complete_workflow.py').read()
t = timeit.timeit(lambda: wdl_rs_parser.PyParser.parse(dsl), number=100)
print(f'Parsed 100 times in {t:.3f}s')
"
```

---

## Docker Build (Optional)

For reproducible builds across different systems:

```dockerfile
FROM python:3.9-slim

# Install Rust
RUN apt-get update && apt-get install -y curl build-essential
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs/ | sh -s -- -y
ENV PATH="/root/.cargo/bin:${PATH}"

# Copy project
WORKDIR /app
COPY . .

# Build and install
RUN pip install maturin
RUN maturin build --release
RUN pip install target/wheels/wdl_rs_parser-*.whl

# Verify
CMD ["python", "-c", "import wdl_rs_parser; print('✓ Build successful')"]
```

Build with:
```bash
docker build -t wdl-rs-parser .
docker run wdl-rs-parser
```

---

## Next Steps

1. **Run Examples**: Try `python examples/example_1_basic_parsing.py`
2. **Explore Code**: Read through `src/lib.rs` for PyO3 patterns
3. **Modify & Extend**: Add new validators or analyzers in `src/validator.rs` and `src/analyzer.rs`
4. **Contribute**: Improve error messages, add new features, optimize performance
