# Overview

`karbeat-dsp` has the common building blocks of digital audio signal
processing, such as oscillators, filters, pitch shifters, and time stretchers.

# Example

Generating a wave with `Oscillator`:

```rust
import karbeat_dsp::prelude::*

let osc = Oscillator(1, "MyOsc");

let mut out_buffer = Vec::with_capacity(512);
let mut phase = 0.0;

// Do something with your osc
osc.output_wave(&mut out_buffer, 44100, 2, 440.0, &mut phase);
```
