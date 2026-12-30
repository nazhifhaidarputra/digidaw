import 'dart:ffi';
import 'dart:typed_data';

import 'package:karbeat/src/rust/api/plugins/opaque.dart';
import 'package:karbeat/src/rust/api/plugins/types.dart';

/// Copies the numbers out of [handle] and releases it. Returns null when it holds something
/// other than 32-bit floats.
///
/// The engine writes to its few buffers again as soon as nobody holds them, so a handle must
/// not wait for the garbage collector, and nothing may read the memory after this.
Float32List? takeNumbers(ZeroCopyHandle handle) {
  try {
    if (handle.dataType() != BufferDataTypeDto.float32) return null;

    final length = handle.lengthElements();
    if (length == 0) return Float32List(0);
    return Float32List.fromList(
      Pointer<Float>.fromAddress(handle.memoryAddress()).asTypedList(length),
    );
  } finally {
    handle.dispose();
  }
}
