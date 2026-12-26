import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:karbeat/core/utils/result_type.dart';
import 'package:karbeat/features/setting/services/midi_controllers_provider.dart';
import 'package:karbeat/features/setting/services/midi_controllers_service.dart';
import 'package:karbeat/features/setting/view/midi_controllers_section.dart';
import 'package:karbeat/src/rust/api/midi_input.dart';
import 'package:karbeat/src/rust/api/project.dart';
import 'package:mocktail/mocktail.dart';

class _MockDawContext extends Mock implements DawContext {}

class _Service extends MidiControllersService {
  final updates = StreamController<List<UiMidiController>>.broadcast();
  List<String> saved = ['Pads'];
  List<String>? applied;

  @override
  Future<Result<List<String>>> loadDisabled() async => Result.ok(saved);

  @override
  Future<Result<void>> saveDisabled(List<String> names) async {
    saved = names;
    return Result.ok(null);
  }

  @override
  Future<Result<void>> applyDisabled(
    DawContext context,
    List<String> names,
  ) async {
    applied = names;
    return Result.ok(null);
  }

  @override
  Stream<List<UiMidiController>> watch(DawContext context) => updates.stream;
}

void main() {
  testWidgets(
    'lists plugged in controllers and remembers the ones turned off',
    (tester) async {
      final service = _Service();
      final container = ProviderContainer(
        overrides: [midiControllersServiceProvider.overrideWithValue(service)],
      );
      addTearDown(container.dispose);
      addTearDown(service.updates.close);
      await container
          .read(midiControllersProvider.notifier)
          .initialize(_MockDawContext());
      expect(service.applied, ['Pads']);

      await tester.pumpWidget(
        UncontrolledProviderScope(
          container: container,
          child: const MaterialApp(
            home: Scaffold(body: MidiControllersSection()),
          ),
        ),
      );
      expect(find.byType(SwitchListTile), findsNothing);

      service.updates.add(const [
        UiMidiController(name: 'Keys', enabled: true, connected: true),
        UiMidiController(name: 'Pads', enabled: false, connected: false),
      ]);
      await tester.pump();
      await tester.pump();
      SwitchListTile tile(String name) =>
          tester.widget(find.widgetWithText(SwitchListTile, name));
      expect(tile('Keys').value, isTrue);
      expect(tile('Pads').value, isFalse);

      await tester.tap(find.widgetWithText(SwitchListTile, 'Keys'));
      await tester.pump();
      expect(tile('Keys').value, isFalse);
      expect(service.applied!.toSet(), {'Keys', 'Pads'});
      expect(service.saved.toSet(), {'Keys', 'Pads'});

      await tester.tap(find.widgetWithText(SwitchListTile, 'Pads'));
      await tester.pump();
      expect(service.saved, ['Keys']);
    },
  );
}
