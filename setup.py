"""
setup.py - Build script for wdl_rs_parser Python package

This script uses maturin to build the Rust extension module.
For development:
    pip install -e .

For building wheel:
    pip install maturin
    maturin build --release
"""

from setuptools import setup

setup(
    name="wdl_rs_parser",
    version="0.1.0",
    description="Production-quality Rust-Python DSL parser using PyO3",
    author="GSOC 2026",
    url="https://github.com/example/wdl-rs-parser",
    python_requires=">=3.7",
    install_requires=[],
    extras_require={
        "dev": ["pytest>=7.0", "black", "mypy"],
    },
)
