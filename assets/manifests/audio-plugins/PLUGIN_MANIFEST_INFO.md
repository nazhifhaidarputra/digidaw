# Audio plugin manifest

## Fields

- `id`: Plugin ID, an integer.
- `name`: Plugin name, a string.
- `author`: Person or organization that made the plugin.
- `is_synth`: `true` for a synth, `false` for an effect.
- `host`: Host API the plugin uses. `native` plugins run directly in Karbeat, without a host API or adapter. Use `vst3` for VST3 plugins, `lv2` for LV2, `clap` for CLAP, `au` for Audio Unit, and so on.
- `parameters`: Parameter specs of the plugin.
