## Overview

This project attempts to build safe, ergonomic CUDA wrappers in Rust where
async operations are represented by Rust futures.

## Development

We are running on an Apple Silicon Mac, so for testing we use Orbstack.

There is already an Intel VM named `intel` with CUDA Toolkit already installed. 
You can launch commands onto it by prefixing `orb -m intel`, for example to build:

```
orb -m intel cargo build
```

To run all tests:

```
orb -m intel cargo test --lib
```
