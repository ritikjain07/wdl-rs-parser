# README: WDL RS Parser - Production-Quality Rust-Python Interoperability Project

## Overview

**WDL RS Parser** is a production-quality demonstration of Rust-Python interoperability using **PyO3**. This project implements a parser, validator, and analyzer for a simplified WDL-inspired DSL (Domain-Specific Language), with all core functionality written in Rust and exposed to Python.

This project is designed as a **proof-of-concept for Google Summer of Code (GSOC) 2026**, showcasing:
- ✅ Clean Rust code with modern best practices
- ✅ Seamless Python integration via PyO3
- ✅ Production-quality error handling and validation
- ✅ Comprehensive testing and documentation
- ✅ Realistic use cases (bioinformatics workflows)

---

## Project Structure

```
wdl_rs_parser/
├── Cargo.toml              # Rust project manifest
├── setup.py                # Python package setup
├── src/
│   ├── lib.rs              # Main library entry point with PyO3 bindings
│   ├── parser.rs           # DSL parser (parsing logic)
│   ├── validator.rs        # Syntax and semantic validator
│   ├── analyzer.rs         # Analysis and pattern detection
│   └── errors.rs           # Custom error types
├── tests/
│   └── integration_tests.rs # Comprehensive Rust tests
├── examples/
│   ├── example_1_basic_parsing.py      # Basic parsing demo
│   ├── example_2_validation.py         # Validation demo
│   ├── example_3_analysis.py           # Analysis demo
│   └── example_4_complete_workflow.py  # Real-world workflow
└── README.md               # This file
```

---

## Key Features

### 1. **Parser** (`src/parser.rs`)
- **Recursive descent parser** for WDL-inspired DSL
- **Supports**:
  - Task definitions (inputs, commands, outputs)
  - Workflow definitions
  - Variable references (`${var_name}`)
- **Output**: Abstract Syntax Tree (AST) with full structure

### 2. **Validator** (`src/validator.rs`)
- **Syntax validation**: Balanced braces, valid identifiers
- **Semantic validation**: Undefined variables, missing outputs
- **Error tracking**: Line numbers and detailed messages
- **Warnings**: Best practice violations

### 3. **Analyzer** (`src/analyzer.rs`)
- **Statistics**: Task count, input/output totals, complexity metrics
- **Pattern detection**:
  - Unused inputs (declared but not used)
  - Undeclared outputs
  - High-complexity tasks
- **Report generation**: Human-readable analysis reports

### 4. **PyO3 Bindings** (`src/lib.rs`)
- **Classes**:
  - `PyParser`: Static methods for parsing
  - `PyValidator`: Static methods for validation
  - `PyAnalyzer`: Static methods for analysis
  - `PyParseError`: Custom exception type
- **Pythonic API**: Arguments and return types match Python conventions

---

## Installation & Build

### Prerequisites
- **Rust** (1.56+): [https://rustup.rs/](https://rustup.rs/)
- **Python** (3.7+): For creating the wheel
- **Cargo**: Comes with Rust

### Step 1: Clone/Setup the Project
```bash
cd "path\to\wdl_rs_parser"
```

### Step 2: Build the Rust Crate
```bash
# Test Rust code first (optional)
cargo test

# Build in release mode for optimal performance
cargo build --release
```

### Step 3: Install Python Package (Development Mode)

Option A: Using setuptools (if maturin is configured)
```bash
pip install -e .
```

Option B: Using maturin (recommended for PyO3)
```bash
# Install maturin
pip install maturin

# Build wheel
maturin build --release

# Install from wheel
pip install target/wheels/wdl_rs_parser-0.1.0-cp*.whl
```

### Step 4: Verify Installation
```python
import wdl_rs_parser
print(dir(wdl_rs_parser))
```

---

## Usage Examples

### Example 1: Basic Parsing
```python
import wdl_rs_parser

wdl_code = """
task hello {
    input: file input_file
    command: echo "test" > output.txt
    output: file result
}
"""

# Parse DSL
parsed = wdl_rs_parser.PyParser.parse(wdl_code)
print(parsed['tasks'])
print(parsed['workflows'])

# Pretty print
print(wdl_rs_parser.PyParser.parse_pretty(wdl_code))
```

### Example 2: Validation
```python
# Validate DSL
validation = wdl_rs_parser.PyValidator.validate(wdl_code)

if validation['is_valid']:
    print("✓ Valid DSL!")
else:
    print("✗ Errors:", validation['errors'])
    print("⚠ Warnings:", validation['warnings'])

# Detailed validation with line numbers
detailed = wdl_rs_parser.PyValidator.validate_detailed(wdl_code)
```

### Example 3: Analysis
```python
# Get statistics
analysis = wdl_rs_parser.PyAnalyzer.analyze(wdl_code)
print(f"Tasks: {analysis['task_count']}")
print(f"Total inputs: {analysis['total_inputs']}")
print(f"Avg inputs/task: {analysis['average_inputs_per_task']}")

# Detect patterns
patterns = wdl_rs_parser.PyAnalyzer.detect_patterns(wdl_code)
print(f"Unused inputs: {patterns['unused_inputs']}")
print(f"Complexity issues: {patterns['complexity_issues']}")
```

See `examples/` directory for complete examples.

---

## Running Examples

```bash
# Make sure the package is installed first
pip install -e .

# Run examples
python examples/example_1_basic_parsing.py
python examples/example_2_validation.py
python examples/example_3_analysis.py
python examples/example_4_complete_workflow.py
```

---

## Testing

### Rust Unit Tests
```bash
cargo test
```

### Rust Integration Tests
```bash
cargo test --test integration_tests
```

### Python Tests (After Installation)
```python
# In Python
import wdl_rs_parser

# Test parser
parsed = wdl_rs_parser.PyParser.parse("task test { command: echo test }")
assert 'tasks' in parsed

# Test validator  
valid = wdl_rs_parser.PyValidator.validate("task test { command: echo }")
assert valid['is_valid']

# Test analyzer
analysis = wdl_rs_parser.PyAnalyzer.analyze("task test { command: echo }")
assert analysis['task_count'] == 1
```

---

## Implementation Details

### DSL Format

The simplified WDL-inspired DSL supports:

```
task task_name {
    input: TYPE_1 var_name_1 TYPE_2 var_name_2 ...
    command: shell_command_with_${var_references}
    output: TYPE_1 output_var_1 TYPE_2 output_var_2 ...
}

workflow workflow_name {
    call task_name
    call another_task
}
```

**Example**:
```wdl
task align {
    input: file reads file reference
    command: bwa mem ${reference} ${reads} > aligned.sam
    output: file alignment
}
```

### Error Handling

- **Custom `ParseError` type** with context information
- **Validation errors** tracked with line numbers
- **PyO3 exception** auto-conversion: Rust errors → Python exceptions
- **Detailed error messages** for debugging

### Performance Characteristics

- **Parsing**: O(n) where n is input size
- **Validation**: O(n) with regex-based checks
- **Analysis**: O(n + m) where m is number of tasks
- **Memory**: Minimal overhead with structure sharing

---

## Why This Project Demonstrates GSoC Readiness

### 1. **Production Quality**
- Clean, modular code with separation of concerns
- Comprehensive error handling
- Well-documented with doc comments
- Follows Rust best practices

### 2. **Rust-Python Interoperability**
- Demonstrates deep PyO3 knowledge
- Clean Python API that feels natural
- Custom type mappings
- Exception handling across language boundaries

### 3. **Real-World Application**
- Inspired by WDL tooling (actual bioinformatics use case)
- Realistic examples (variant calling pipeline)
- Practical validation and analysis features

### 4. **Testing & Documentation**
- Unit tests, integration tests
- Example scripts for all major features
- Comprehensive README
- Inline code documentation

### 5. **Extensibility**
- Easy to add new validators
- Pattern detection is pluggable
- Clear architecture for future features

---

## Future Enhancements

- [ ] Support for more complex DSL features (scatters, optionals)
- [ ] Performance profiling and optimization
- [ ] CLI tool for linting and validation
- [ ] IDE integration (LSP support)
- [ ] Serialization to JSON/YAML
- [ ] Type inference system
- [ ] Optimization suggestions

---

## Technical Stack

| Component | Technology | Version |
|-----------|-----------|---------|
| Language | Rust | 2021 edition |
| Python Bridge | PyO3 | 0.20 |
| Testing | Cargo test | Built-in |
| Documentation | Doc comments | Standard |
| Parsing | Regex | 1.10 |
| Serialization | Serde | 1.0 |

---

## Development Workflow

### Adding a New Validation Rule
1. Add logic to `Validator::validate()` in `src/validator.rs`
2. Add corresponding test in `tests/integration_tests.rs`
3. Run `cargo test` to verify
4. Update example scripts if needed

### Adding Analysis Features
1. Implement in `Analyzer` struct in `src/analyzer.rs`
2. Add PyO3 wrapper method in `src/lib.rs`
3. Add tests and example usage
4. Document in this README

---

## License

Example project for educational purposes.

---

## Acknowledgments

This project demonstrates concepts from:
- The Broad Institute's WDL specification ([https://github.com/openwdl/wdl](https://github.com/openwdl/wdl))
- PyO3 documentation and examples ([https://pyo3.rs](https://pyo3.rs))
- Rust language best practices
"# wdl-rs-parser" 
