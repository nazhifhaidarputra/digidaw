import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/features/workspace/services/export_service.dart';
import 'package:karbeat/shared/models/export_audio.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:karbeat/src/rust/frb_generated.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _MockRustLibApi extends Mock implements RustLibApi {}

void main() {
  test('a MIDI export writes the range to a .mid file', () async {
    final api = _MockRustLibApi();
    final ctx = _MockDawContext();
    const range = ExportRangeDTO.ticks(startTick: 960, endTick: 3840);
    registerFallbackValue(ctx);
    registerFallbackValue(range);
    RustLib.initMock(api: api);
    when(
      () => api.crateApiProjectExportProjectMidi(
        ctx: any(named: 'ctx'),
        outputPath: any(named: 'outputPath'),
        range: any(named: 'range'),
      ),
    ).thenAnswer((_) async {});

    final progress = await exportProject(
      ctx: ctx,
      path: '/music',
      soundfileName: 'Song',
      format: ExportFormat.midi,
      sampleRate: SampleRate.hz44100,
      tailHandling: TailHandling.leaveRemainder,
      range: range,
    ).toList();

    expect(progress, [1]);
    verify(
      () => api.crateApiProjectExportProjectMidi(
        ctx: ctx,
        outputPath: '/music/Song.mid',
        range: range,
      ),
    ).called(1);
  });
}
