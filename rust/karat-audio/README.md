# karat-audio

Audio output and input that keeps running when devices change, for players, instruments, and
audio workstations. Built on [CPAL](https://github.com/RustAudio/cpal).

It handles devices that are unplugged, busy, or missing, drivers that switch the sample rate, and
input and output clocks that drift apart. It also tells you which sample is heard right now.

## Play a file

```no_run
use karat_audio::Player;

let player = Player::open("song.flac")?;
player.play();
player.wait();
# Ok::<(), karat_audio::AudioError>(())
```

`Player` pauses, seeks to the exact sample, repeats a part without a gap, changes the volume
smoothly, and reports the position you hear. It needs little memory, even for large files:

- Uncompressed WAV files, also beyond 4 GiB, are mapped into memory and read in place.
- Other formats (MP3, FLAC, Ogg Vorbis, AAC, ALAC, and more, through
  [Symphonia](https://github.com/pdeljanov/Symphonia)) are decoded two seconds ahead, on a thread
  of their own. Opus is not supported.

If another program shortens a mapped file while it plays, Unix systems end your process. Choose
`FileAccess::Buffered` for files that may change.

## Render your own audio

```no_run
use karat_audio::{AudioStream, BlockTime, InputBlock};

let stream = AudioStream::builder().start(|| {
    // Runs on the audio thread, so the state needs neither `Send` nor locks.
    let mut phase = 0.0_f32;

    move |_input: InputBlock<'_>, output: &mut [f32], time: BlockTime| {
        for frame in output.chunks_exact_mut(time.channels) {
            phase = (phase + 440.0 / time.sample_rate as f32).fract();
            frame.fill((phase * std::f32::consts::TAU).sin() * 0.1);
        }
    }
})?;
# Ok::<(), karat_audio::AudioError>(())
```

To be told about format changes, implement `AudioProcessor` instead of passing a closure. The
processor is kept when the device changes. If headphones are unplugged, it continues with the next
sample on the speakers.

### Settings

The settings are in `StreamConfig`. Change them while the stream runs with
`stream.configure(|config| …)`.

| Setting | Choices |
| --- | --- |
| `outputs` | Devices in order of preference |
| `channels` | `Device`, `Exact(n)`, or `AtMost(n)`, for output and input |
| `channel_map` | Which of your channels each device channel plays |
| `sample_rate` | The device's rate, or a fixed rate that is resampled |
| `block_frames` | Frames you render at a time |
| `latency` | `Balanced`, `Low`, or a number of frames |
| `input` | Devices to record from, resampled and kept in step with the output |
| `retry` | When and how often failing devices are tried again |

### When devices fail

Missing devices are skipped. A busy device is tried a few times before the stream moves on to the
next one in the list. `stream.info()` and `on_state` report which device you asked for, which one
plays, and why. The stream stays on the fallback until you call `retry_devices`, so the sound does
not switch back on its own.

With JACK, another program can hold the device at a different rate from the one the server reports.
The stream measures the output and input rates separately and follows them without reopening. This
crate never starts a JACK server.

Changing only the input leaves the output playing. If a device almost stops asking for audio, the
stream reports `AudioError::Stalled`, closes the device for a few seconds, and opens it again.

### Linux: PipeWire can leave the sound card silent

PipeWire can be set to allow several sample rates. If another program makes it change the card's
rate just as a stream opens, the card can fail. It then stays silent for every program until nothing
has used it for about five seconds. This is a fault in PipeWire, and it happens with JACK and ALSA.

The stream reports `AudioError::Stalled`, waits, and opens the device again. That cannot help while
another program keeps playing, so show the message to your users. The times are `stall_timeout` and
`stall_pause` in `RetryPolicy`; keep the pause above five seconds.

Users can prevent it by allowing a single rate in their PipeWire configuration, such as
`~/.config/pipewire/pipewire.conf.d/clock.conf`, and logging in again:

```text
context.properties = {
    default.clock.rate = 48000
    default.clock.allowed-rates = [ 48000 ]
}
```

`pw-metadata -n settings` shows the rates that are allowed now.

## Draw what is heard

```no_run
use karat_audio::{Db, Player, VisualMessage, VisualsConfig};

let mut player = Player::builder()
    .visuals(VisualsConfig::default())
    .open("song.flac")?;
let mut visuals = player.take_visuals().expect("asked for above");
player.play();

// For every picture:
while let Some(message) = visuals.heard() {
    match message {
        VisualMessage::Waveform(chunk) => {
            for channel in chunk.linear() {
                println!("from {} to {}", channel.min, channel.max);
            }
        }
        VisualMessage::Mel(column) => {
            let amplitudes = column.linear();
            let decibels: Vec<_> = column.db(Db::new(-80.0)).collect();
            println!("{amplitudes:?} {decibels:?}");
        }
    }
}
# Ok::<(), karat_audio::AudioError>(())
```

## Features

| Feature | Default | Adds |
| --- | --- | --- |
| `device` | yes | Devices, streams, and the player for WAV files |
| `decode` | yes | Compressed files |
| `analysis` | yes | Waveform and mel data |
| `serde` | no | Serialization of settings |
| `jack` | no | The JACK host |
| `asio` | no | The ASIO host on Windows, which needs its SDK to build |

With no features enabled, only the `Db` and `Linear` types are left.

## Examples

```sh
cargo run --example play_file -- song.mp3
cargo run --example mic_monitor
cargo run --example spectrogram -- song.flac
```

## License

MIT
