# Third-Party Licenses

The compiled WebAssembly binary (`wasm/ttf_woff2_bg.wasm`) statically links the
following open-source Rust crates, all distributed under the MIT License (and/or
Apache-2.0):

- **mbrotli** (`0.5.23`) — MIT OR Apache-2.0  
  Copyright (c) 2026 mbrotli contributors  
  https://github.com/M-Compressors/mbrotli  
  Portions derived from Google Brotli (https://github.com/google/brotli), MIT License:  
  Copyright (c) 2009, 2010, 2013-2016 by the Brotli Authors.

- **ttf-parser** (`0.25`) — MIT OR Apache-2.0  
  Copyright (c) RazrFalcon and ttf-parser contributors  
  https://github.com/harfbuzz/ttf-parser

- **wasm-bindgen** (`0.2`) & **js-sys** (`0.3`) — MIT OR Apache-2.0  
  Copyright (c) Alex Crichton and wasm-bindgen contributors  
  https://github.com/wasm-bindgen/wasm-bindgen

- **fearless_simd** (`1`), **branches** (`0.5`), **thiserror** (`2`) — MIT OR Apache-2.0  
  Transitive Rust dependencies used by `mbrotli`.

---

## MIT License (applies to the MIT-licensed components above)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
