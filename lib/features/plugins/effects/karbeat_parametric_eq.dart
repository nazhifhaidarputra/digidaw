import 'dart:math';
import 'dart:typed_data';

import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:karbeat/app/theme/app_depth.dart';
import 'package:karbeat/app/theme/app_radius.dart';
import 'package:karbeat/core/l10n/localizer.dart';
import 'package:karbeat/core/utils/oklch.dart';
import 'package:karbeat/core/widgets/digidaw_plugin_widgets/widgets.dart';
import 'package:karbeat/core/widgets/plugin_parameter_widget.dart';
import 'package:karbeat/features/plugins/abstract_plugin_screen.dart';
import 'package:karbeat/features/plugins/widgets/builtin/anchored_panel.dart';
import 'package:karbeat/features/plugins/widgets/builtin/param_formats.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_controls.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_graph.dart';
import 'package:karbeat/features/plugins/widgets/builtin/plugin_segments.dart';
import 'package:karbeat/features/plugins/widgets/builtin/telemetry_numbers.dart';
import 'package:karbeat/generated/plugins/param_eq.dart';
import 'package:karbeat/src/rust/api/plugin.dart' as plugin_api;
import 'package:karbeat/src/rust/api/plugin.dart';
import 'package:karbeat/src/rust/api/plugins/opaque.dart';

/// Math helpers for Logarithmic Frequency Mapping
const double minFreq = 20.0;
const double maxFreq = 20000.0;
const double minGain = -24.0;
const double maxGain = 24.0;

double _freqToX(double freq, double width) {
  final minF = log(minFreq) / ln10;
  final maxF = log(maxFreq) / ln10;
  final val = log(freq.clamp(minFreq, maxFreq)) / ln10;
  return ((val - minF) / (maxF - minF)) * width;
}

double _xToFreq(double x, double width) {
  final minF = log(minFreq) / ln10;
  final maxF = log(maxFreq) / ln10;
  final val = (x / width) * (maxF - minF) + minF;
  return pow(10, val).toDouble();
}

double _gainToY(double gain, double height) {
  // Y is inverted (0 at top, height at bottom)
  final normalized = (gain - minGain) / (maxGain - minGain);
  return height - (normalized * height);
}

double _yToGain(double y, double height) {
  final normalized = 1.0 - (y / height).clamp(0.0, 1.0);
  return (normalized * (maxGain - minGain)) + minGain;
}

/// Bundles the 6 generated UiPluginParameter specs that make up one EQ band.
/// This replaces path-string construction (e.g. "band$i/freq") with direct
/// references to the generated constants.
class BandSpecs {
  final UiPluginParameter freq;
  final UiPluginParameter gain;
  final UiPluginParameter q;
  final UiPluginParameter active;
  final UiPluginParameter type;
  final UiPluginParameter slope;

  const BandSpecs({
    required this.freq,
    required this.gain,
    required this.q,
    required this.active,
    required this.type,
    required this.slope,
  });

  List<UiPluginParameter> get all => [freq, gain, q, active, type, slope];
}

/// The parameters of one signal that an equalizer filters, and the name of the
/// telemetry buffer with its spectrum and curve.
class EqSectionSpecs {
  final String buffer;
  final UiPluginParameter baseGain;
  final List<BandSpecs> bands;

  const EqSectionSpecs({
    required this.buffer,
    required this.baseGain,
    required this.bands,
  });
}

/// Ordered list of band specs, indexed 0..7, built from the generated class.
final List<BandSpecs> _bandSpecs = [
  BandSpecs(
    freq: DigiParametricEQSpecs.band0Freq,
    gain: DigiParametricEQSpecs.band0Gain,
    q: DigiParametricEQSpecs.band0Q,
    active: DigiParametricEQSpecs.band0Active,
    type: DigiParametricEQSpecs.band0Type,
    slope: DigiParametricEQSpecs.band0Slope,
  ),
  BandSpecs(
    freq: DigiParametricEQSpecs.band1Freq,
    gain: DigiParametricEQSpecs.band1Gain,
    q: DigiParametricEQSpecs.band1Q,
    active: DigiParametricEQSpecs.band1Active,
    type: DigiParametricEQSpecs.band1Type,
    slope: DigiParametricEQSpecs.band1Slope,
  ),
  BandSpecs(
    freq: DigiParametricEQSpecs.band2Freq,
    gain: DigiParametricEQSpecs.band2Gain,
    q: DigiParametricEQSpecs.band2Q,
    active: DigiParametricEQSpecs.band2Active,
    type: DigiParametricEQSpecs.band2Type,
    slope: DigiParametricEQSpecs.band2Slope,
  ),
  BandSpecs(
    freq: DigiParametricEQSpecs.band3Freq,
    gain: DigiParametricEQSpecs.band3Gain,
    q: DigiParametricEQSpecs.band3Q,
    active: DigiParametricEQSpecs.band3Active,
    type: DigiParametricEQSpecs.band3Type,
    slope: DigiParametricEQSpecs.band3Slope,
  ),
  BandSpecs(
    freq: DigiParametricEQSpecs.band4Freq,
    gain: DigiParametricEQSpecs.band4Gain,
    q: DigiParametricEQSpecs.band4Q,
    active: DigiParametricEQSpecs.band4Active,
    type: DigiParametricEQSpecs.band4Type,
    slope: DigiParametricEQSpecs.band4Slope,
  ),
  BandSpecs(
    freq: DigiParametricEQSpecs.band5Freq,
    gain: DigiParametricEQSpecs.band5Gain,
    q: DigiParametricEQSpecs.band5Q,
    active: DigiParametricEQSpecs.band5Active,
    type: DigiParametricEQSpecs.band5Type,
    slope: DigiParametricEQSpecs.band5Slope,
  ),
  BandSpecs(
    freq: DigiParametricEQSpecs.band6Freq,
    gain: DigiParametricEQSpecs.band6Gain,
    q: DigiParametricEQSpecs.band6Q,
    active: DigiParametricEQSpecs.band6Active,
    type: DigiParametricEQSpecs.band6Type,
    slope: DigiParametricEQSpecs.band6Slope,
  ),
  BandSpecs(
    freq: DigiParametricEQSpecs.band7Freq,
    gain: DigiParametricEQSpecs.band7Gain,
    q: DigiParametricEQSpecs.band7Q,
    active: DigiParametricEQSpecs.band7Active,
    type: DigiParametricEQSpecs.band7Type,
    slope: DigiParametricEQSpecs.band7Slope,
  ),
];

/// Data model for an EQ Band
class EqBand {
  bool active;
  int filterType;
  double freq;
  double gain;
  double q;
  int order; // 0=12dB/oct, 1=24dB, 2=36dB, 3=48dB

  EqBand({
    required this.active,
    required this.filterType,
    required this.freq,
    required this.gain,
    required this.q,
    this.order = 0,
  });

  /// Builds a band initialized from the generated default values for band [index].
  factory EqBand.fromSpecs(BandSpecs specs) {
    return EqBand(
      active: specs.active.defaultValue > 0.5,
      filterType: specs.type.defaultValue.toInt(),
      freq: specs.freq.defaultValue,
      gain: specs.gain.defaultValue,
      q: specs.q.defaultValue,
      order: specs.slope.defaultValue.toInt(),
    );
  }
}

/// What the screen knows of one [EqSectionSpecs].
class _EqSection {
  _EqSection(this.specs)
    : masterGain = specs.baseGain.defaultValue,
      bands = specs.bands.map(EqBand.fromSpecs).toList();

  final EqSectionSpecs specs;
  final List<EqBand> bands;
  double masterGain;

  // Curve and spectrum from the engine, as frequencies and levels in turn.
  Float32List? magnitude;
  Float32List? spectrum;
}

class KarbeatParametricEq extends AbstractPluginScreen {
  const KarbeatParametricEq({super.key, required super.target});

  @override
  KarbeatParametricEqState createState() => KarbeatParametricEqState();
}

class KarbeatParametricEqState
    extends EqualizerScreenState<KarbeatParametricEq> {
  @override
  String get pluginName => DigiParametricEQSpecs.name;

  @override
  List<EqSectionSpecs> get sectionSpecs => [
    EqSectionSpecs(
      buffer: 'telemetry',
      baseGain: DigiParametricEQSpecs.baseGain,
      bands: _bandSpecs,
    ),
  ];
}

/// Screen of an equalizer: the curve and the spectrum above a strip for each
/// band. With more than one section, buttons choose which one it shows.
abstract class EqualizerScreenState<T extends AbstractPluginScreen>
    extends AbstractPluginScreenState<T>
    with PluginControls<T> {
  late final List<_EqSection> _sections = [
    for (final specs in sectionSpecs) _EqSection(specs),
  ];
  int _sectionIndex = 0;
  int? _draggingNodeIndex;
  int? _hoveredNodeIndex;

  /// The band that the graph and the strips mark as chosen.
  int? _selectedNodeIndex;

  /// Where the editor of the chosen band is, as shares of the graph's size.
  /// It stays there while its own knobs move the band. Null while it is closed.
  Offset? _editorAnchor;

  /// The Q that a touchpad scrolls.
  UiPluginParameter? _scrolledQ;

  final _graphFocus = FocusNode(debugLabel: 'Equalizer graph');
  final _editorFocus = FocusNode(
    debugLabel: 'Equalizer band editor',
    skipTraversal: true,
  );
  bool _isGraphFocused = false;

  late final List<GlobalKey> _stripKeys = [
    for (final _ in sectionSpecs.first.bands) GlobalKey(),
  ];

  /// How close to a band the pointer has to be, in pixels.
  static const double _nodeReach = 30;

  /// Pixels to scroll from the lowest Q to the highest.
  static const double _fullScroll = 2500;

  static const double _editorWidth = 300;

  /// Height below which the section buttons move beside the graph.
  static const double _shortGraph = 240;
  static const double _buttonColumnWidth = 104;

  /// The signals the equalizer filters.
  @protected
  List<EqSectionSpecs> get sectionSpecs;

  /// Names of the sections, for their buttons.
  @protected
  List<String> get sectionLabels => const [];

  _EqSection get _section => _sections[_sectionIndex];
  List<EqBand> get bands => _section.bands;

  final List<Color> _bandColors = [
    Colors.redAccent,
    Colors.orangeAccent,
    Colors.yellowAccent,
    Colors.greenAccent,
    Colors.lightBlueAccent,
    Colors.cyanAccent,
    Colors.purpleAccent,
    Colors.pinkAccent,
  ];

  // 1. Tell the base class which blobs packed by Rust we want
  @override
  List<String> getRequestedZeroCopyBuffers() => [
    for (final specs in sectionSpecs) specs.buffer,
  ];

  @override
  void initState() {
    super.initState();
    plugin_api.executeLivePluginCommand(
      ctx: ctx,
      target: widget.target,
      command: "SET_MAGNITUDE_ACTIVE",
      payloadJson: '{"active": true}',
    );
    plugin_api.executeLivePluginCommand(
      ctx: ctx,
      target: widget.target,
      command: "SET_SPECTRUM_ACTIVE",
      payloadJson: '{"active": true}',
    );
  }

  @override
  void dispose() {
    plugin_api.executeLivePluginCommand(
      ctx: ctx,
      target: widget.target,
      command: "SET_MAGNITUDE_ACTIVE",
      payloadJson: '{"active": false}',
    );
    plugin_api.executeLivePluginCommand(
      ctx: ctx,
      target: widget.target,
      command: "SET_SPECTRUM_ACTIVE",
      payloadJson: '{"active": false}',
    );
    _graphFocus.dispose();
    _editorFocus.dispose();
    super.dispose();
  }

  // 2. The base class's 60 FPS Ticker automatically feeds us the lock-free data
  @override
  void onZeroCopyBuffersReceived(Map<String, ZeroCopyHandle> buffers) {
    var isUpdated = false;

    for (final section in _sections) {
      final handle = buffers[section.specs.buffer];
      final numbers = handle == null ? null : takeNumbers(handle);

      // The lengths of the spectrum and of the curve come first
      if (numbers == null || numbers.length < 2) continue;
      final spectrumEnd = 2 + numbers[0].toInt();
      final magnitudeEnd = spectrumEnd + numbers[1].toInt();
      if (numbers.length < magnitudeEnd) continue;

      section.spectrum = Float32List.sublistView(numbers, 2, spectrumEnd);
      section.magnitude = Float32List.sublistView(
        numbers,
        spectrumEnd,
        magnitudeEnd,
      );
      isUpdated = true;
    }
    if (isUpdated) setState(() {});
  }

  @override
  void onParametersUpdated() {
    super.onParametersUpdated();
    _applyParametersToState();
  }

  void _applyParametersToState() {
    final valuesById = {for (final p in parameters) p.id: p.value};

    for (final section in _sections) {
      final baseGain = valuesById[section.specs.baseGain.id];
      if (baseGain != null) section.masterGain = baseGain;

      for (final (index, band) in section.bands.indexed) {
        _applyToBand(band, section.specs.bands[index], valuesById);
      }
    }
  }

  void _applyToBand(EqBand band, BandSpecs specs, Map<int, double> valuesById) {
    final activeVal = valuesById[specs.active.id];
    if (activeVal != null) band.active = activeVal > 0.5;

    final typeVal = valuesById[specs.type.id];
    if (typeVal != null) band.filterType = typeVal.toInt();

    final freqVal = valuesById[specs.freq.id];
    if (freqVal != null) band.freq = freqVal;

    final qVal = valuesById[specs.q.id];
    if (qVal != null) band.q = qVal;

    final gainVal = valuesById[specs.gain.id];
    if (gainVal != null) band.gain = gainVal;

    final slopeVal = valuesById[specs.slope.id];
    if (slopeVal != null) band.order = slopeVal.toInt();
  }

  // ==== Backend Communication ====

  void _updateMasterGain(double value) {
    setState(() => _section.masterGain = value);
    setParameter(_section.specs.baseGain.id, value);
  }

  void _updateBandParam(int bandIdx, int paramType, double value) {
    final specs = _section.specs.bands[bandIdx];
    late final UiPluginParameter targetParam;

    setState(() {
      final band = bands[bandIdx];
      switch (paramType) {
        case 0:
          band.freq = value;
          targetParam = specs.freq;
          break;
        case 1:
          band.gain = value;
          targetParam = specs.gain;
          break;
        case 2:
          band.q = value;
          targetParam = specs.q;
          break;
        case 3:
          band.active = value > 0.5;
          targetParam = specs.active;
          break;
        case 4:
          band.filterType = value.toInt();
          targetParam = specs.type;
          break;
        case 5:
          band.order = value.toInt();
          targetParam = specs.slope;
          break;
        default:
          throw ArgumentError('Unknown paramType: $paramType');
      }
    });

    setParameter(targetParam.id, value);
  }

  // === Graph Interaction ===

  static Offset _placeOf(EqBand band, Size size) =>
      Offset(_freqToX(band.freq, size.width), _gainToY(band.gain, size.height));

  /// The band closest to [position]. One that is switched off only counts when
  /// no other is in reach.
  int? _bandAt(Offset position, Size size) {
    int? closest({required bool isActive}) {
      var distance = _nodeReach;
      int? index;
      for (final (i, band) in bands.indexed) {
        if (band.active != isActive) continue;
        final next = (_placeOf(band, size) - position).distance;
        if (next >= distance) continue;
        distance = next;
        index = i;
      }
      return index;
    }

    return closest(isActive: true) ?? closest(isActive: false);
  }

  /// Marks band [index] and scrolls to its strip.
  void _selectBand(int index) {
    setState(() => _selectedNodeIndex = index);

    final strip = _stripKeys[index].currentContext;
    if (strip == null) return;
    for (final policy in const [
      ScrollPositionAlignmentPolicy.keepVisibleAtEnd,
      ScrollPositionAlignmentPolicy.keepVisibleAtStart,
    ]) {
      Scrollable.ensureVisible(
        strip,
        alignmentPolicy: policy,
        duration: MediaQuery.disableAnimationsOf(context)
            ? Duration.zero
            : const Duration(milliseconds: 150),
      );
    }
  }

  void _openEditor(int index) {
    _selectBand(index);
    setState(() => _editorAnchor = _placeOf(bands[index], const Size(1, 1)));
    _editorFocus.requestFocus();
  }

  void _closeEditor() => setState(() => _editorAnchor = null);

  void _onGraphTap(Offset position, Size size) {
    final index = _bandAt(position, size);
    if (index == null) {
      setState(() {
        _selectedNodeIndex = null;
        _editorAnchor = null;
      });
    } else if (index == _selectedNodeIndex && _editorAnchor != null) {
      _closeEditor();
    } else {
      _openEditor(index);
    }
  }

  void _hoverGraph(int? index) {
    if (index != _hoveredNodeIndex) setState(() => _hoveredNodeIndex = index);
  }

  /// Narrows or widens a band, by the same factor for the same distance.
  void _scrollQ(UiPluginParameter spec, double distance) {
    final position = KnobTaper.logarithmic.toPosition(
      valueOf(spec),
      spec.min,
      spec.max,
    );
    setParameter(
      spec.id,
      KnobTaper.logarithmic.toValue(
        position - distance / _fullScroll,
        spec.min,
        spec.max,
      ),
    );
  }

  void _onGraphScroll(PointerSignalEvent event, Size size) {
    if (event is! PointerScrollEvent || event.scrollDelta.dy == 0) return;
    final index = _bandAt(event.localPosition, size);
    if (index == null) return;

    GestureBinding.instance.pointerSignalResolver.register(event, (_) {
      final spec = _section.specs.bands[index].q;
      beginParameterEdit(spec.id);
      _scrollQ(spec, event.scrollDelta.dy);
      endParameterEdit(spec.id);
    });
  }

  void _onTouchpadStart(PointerPanZoomStartEvent event, Size size) {
    final index = _bandAt(event.localPosition, size);
    if (index == null) return;
    final spec = _section.specs.bands[index].q;
    _scrolledQ = spec;
    beginParameterEdit(spec.id);
  }

  void _onTouchpadScroll(PointerPanZoomUpdateEvent event) {
    final spec = _scrolledQ;
    if (spec != null) _scrollQ(spec, -event.panDelta.dy);
  }

  void _onTouchpadEnd() {
    final spec = _scrolledQ;
    if (spec != null) endParameterEdit(spec.id);
    _scrolledQ = null;
  }

  /// The arrow keys go from band to band, and Enter opens the editor.
  KeyEventResult _onGraphKey(FocusNode node, KeyEvent event) {
    if (event is KeyUpEvent || !node.hasPrimaryFocus) {
      return KeyEventResult.ignored;
    }
    final selected = _selectedNodeIndex;
    switch (event.logicalKey) {
      case LogicalKeyboardKey.arrowRight:
        _selectBand(selected == null ? 0 : (selected + 1) % bands.length);
      case LogicalKeyboardKey.arrowLeft:
        _selectBand(((selected ?? bands.length) - 1) % bands.length);
      case LogicalKeyboardKey.enter when selected != null:
        _openEditor(selected);
      default:
        return KeyEventResult.ignored;
    }
    return KeyEventResult.handled;
  }

  /// Gives band [index] the values it has in a new equalizer, as one edit.
  void _resetBand(int index) {
    final specs = _section.specs.bands[index].all;
    for (final spec in specs) {
      beginParameterEdit(spec.id);
    }
    for (final spec in specs) {
      setParameter(spec.id, spec.value);
    }
    for (final spec in specs) {
      endParameterEdit(spec.id);
    }
  }

  void _onGraphPanStart(DragStartDetails details, BoxConstraints constraints) {
    final index = _bandAt(details.localPosition, constraints.biggest);
    if (index == null) return;

    _selectBand(index);
    setState(() => _draggingNodeIndex = index);
    final specs = _section.specs.bands[index];
    beginParameterEdit(specs.freq.id);
    beginParameterEdit(specs.gain.id);
  }

  void _onGraphPanUpdate(
    DragUpdateDetails details,
    BoxConstraints constraints,
  ) {
    if (_draggingNodeIndex == null) return;

    final localPos = details.localPosition;
    final newFreq = _xToFreq(localPos.dx, constraints.maxWidth);
    final newGain = _yToGain(localPos.dy, constraints.maxHeight);

    _updateBandParam(_draggingNodeIndex!, 0, newFreq.clamp(minFreq, maxFreq));
    _updateBandParam(_draggingNodeIndex!, 1, newGain.clamp(minGain, maxGain));
  }

  void _onGraphPanEnd() {
    final index = _draggingNodeIndex;
    if (index == null) return;

    final specs = _section.specs.bands[index];
    endParameterEdit(specs.freq.id);
    endParameterEdit(specs.gain.id);
    setState(() {
      _draggingNodeIndex = null;
      // An open editor follows the band it belongs to.
      if (_editorAnchor != null) {
        _editorAnchor = _placeOf(bands[index], const Size(1, 1));
      }
    });
  }

  @override
  Widget buildInterface(BuildContext context) => CallbackShortcuts(
    bindings: {
      if (_editorAnchor != null)
        const SingleActivator(LogicalKeyboardKey.escape): () {
          _closeEditor();
          _graphFocus.requestFocus();
        },
    },
    child: _buildPage(context),
  );

  Widget _buildPage(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      color: colors.surface,
      child: Column(
        children: [
          // TOP: Response Curve
          Expanded(flex: 3, child: _buildGraph(context)),

          // BOTTOM: Controls
          Expanded(
            flex: 2,
            child: Container(
              padding: const EdgeInsets.symmetric(vertical: 8),
              decoration: BoxDecoration(
                border: Border(top: BorderSide(color: colors.border)),
              ),
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  _buildMasterStrip(),
                  Container(
                    width: 1,
                    color: colors.borderSubtle,
                    margin: const EdgeInsets.symmetric(horizontal: 8),
                  ),
                  Expanded(
                    child: SingleChildScrollView(
                      scrollDirection: Axis.horizontal,
                      physics: const BouncingScrollPhysics(),
                      child: Row(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: List.generate(
                          bands.length,
                          (index) => _buildBandStrip(index),
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  /// The graph, below the buttons of the sections. In a short window they are
  /// beside it.
  Widget _buildGraph(BuildContext context) {
    final graph = _buildResponseCurve(context);
    if (_sections.length < 2) return graph;

    final buttons = PluginSegments(
      labels: sectionLabels,
      selected: _sectionIndex,
      onSelected: (index) {
        _onGraphPanEnd();
        setState(() {
          _sectionIndex = index;
          _selectedNodeIndex = null;
          _hoveredNodeIndex = null;
          _editorAnchor = null;
        });
      },
    );

    return LayoutBuilder(
      builder: (context, constraints) => constraints.maxHeight < _shortGraph
          ? Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Container(
                  width: _buttonColumnWidth,
                  padding: const EdgeInsets.only(left: 16, top: 16),
                  child: buttons,
                ),
                Expanded(child: graph),
              ],
            )
          : Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
                  child: buttons,
                ),
                Expanded(child: graph),
              ],
            ),
    );
  }

  Widget _buildResponseCurve(BuildContext context) {
    final colors = Theme.of(context).colorScheme;

    return Container(
      margin: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: colors.surfaceContainerLow,
        borderRadius: AppRadius.circular(AppRadius.md),
        border: Border.all(
          color: _isGraphFocused ? colors.primary : colors.border,
        ),
      ),
      child: ClipRRect(
        borderRadius: AppRadius.inner(AppRadius.md, 1),
        child: Focus(
          focusNode: _graphFocus,
          onKeyEvent: _onGraphKey,
          onFocusChange: (_) =>
              setState(() => _isGraphFocused = _graphFocus.hasPrimaryFocus),
          child: Semantics(
            label: tr('plugins-frequency-response'),
            child: LayoutBuilder(
              builder: (context, constraints) => AnchoredPanel(
                // Out of the way while the band is dragged.
                anchor: _draggingNodeIndex == null ? _editorAnchor : null,
                panel: _buildEditor,
                child: _buildGraphInput(constraints, _buildCurves(context)),
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildGraphInput(BoxConstraints constraints, Widget child) {
    final size = constraints.biggest;
    return MouseRegion(
      cursor: _hoveredNodeIndex == null
          ? MouseCursor.defer
          : SystemMouseCursors.grab,
      onHover: (event) => _hoverGraph(_bandAt(event.localPosition, size)),
      onExit: (_) => _hoverGraph(null),
      child: Listener(
        onPointerSignal: (event) => _onGraphScroll(event, size),
        onPointerPanZoomStart: (event) => _onTouchpadStart(event, size),
        onPointerPanZoomUpdate: _onTouchpadScroll,
        onPointerPanZoomEnd: (_) => _onTouchpadEnd(),
        child: GestureDetector(
          // Two fingers on a touchpad scroll the Q. They would drag otherwise.
          supportedDevices: {...PointerDeviceKind.values}
            ..remove(PointerDeviceKind.trackpad),
          dragStartBehavior: DragStartBehavior.down,
          onTapUp: (d) => _onGraphTap(d.localPosition, size),
          onSecondaryTapUp: (d) => _onGraphTap(d.localPosition, size),
          onPanStart: (d) => _onGraphPanStart(d, constraints),
          onPanUpdate: (d) => _onGraphPanUpdate(d, constraints),
          onPanEnd: (_) => _onGraphPanEnd(),
          onPanCancel: _onGraphPanEnd,
          child: child,
        ),
      ),
    );
  }

  Widget _buildCurves(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;

    return CustomPaint(
      size: Size.infinite,
      painter: _EqResponsePainter(
        bands: bands,
        bandColors: _bandColors,
        activeNodeIndex: _draggingNodeIndex,
        hoveredNodeIndex: _hoveredNodeIndex,
        selectedNodeIndex: _selectedNodeIndex,
        magnitudeBuffer: _section.magnitude,
        spectrumBuffer: _section.spectrum,
        otherCurves: [
          for (final (index, section) in _sections.indexed)
            if (index != _sectionIndex)
              (label: sectionLabels[index], magnitude: section.magnitude),
        ],
        otherColor: colors.secondary,
        gridColor: colors.onSurface.withValues(alpha: 0.08),
        axisColor: colors.onSurface.withValues(alpha: 0.54),
        spectrumColor: colors.onSurface,
        responseColor: colors.primary,
        surfaceColor: colors.surfaceContainerHigh,
        labelStyle: theme.textTheme.labelSmall?.copyWith(
          color: colors.onSurfaceVariant,
          fontSize: 10,
        ),
        nodeTextStyle: theme.textTheme.labelSmall?.copyWith(
          color: colors.surface,
          fontSize: 9,
          fontWeight: FontWeight.bold,
        ),
        readoutStyle: theme.textTheme.labelSmall?.copyWith(
          color: colors.onSurface,
          fontSize: 11,
          letterSpacing: 0,
          fontFeatures: const [FontFeature.tabularFigures()],
        ),
      ),
    );
  }

  /// Every setting of the chosen band, shown beside it on the graph.
  Widget _buildEditor(BuildContext context) {
    final index = _selectedNodeIndex;
    if (index == null) return const SizedBox.shrink();
    final specs = _section.specs.bands[index];
    const menuWidth = (_editorWidth - 24 - 12) / 2;

    return Focus(
      focusNode: _editorFocus,
      child: SizedBox(
        width: _editorWidth,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(12, 6, 12, 8),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            spacing: 8,
            children: [
              _buildEditorHeader(context, index),
              Row(
                spacing: 12,
                children: [
                  choiceMenu(specs.type, width: menuWidth),
                  choiceMenu(specs.slope, width: menuWidth),
                ],
              ),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  knob(
                    specs.freq,
                    label: tr('plugins-eq-frequency'),
                    format: formatHz,
                    taper: KnobTaper.logarithmic,
                    diameter: 44,
                  ),
                  knob(
                    specs.gain,
                    label: tr('plugins-eq-gain'),
                    format: formatDb,
                    diameter: 44,
                  ),
                  knob(
                    specs.q,
                    format: formatNumber,
                    taper: KnobTaper.logarithmic,
                    diameter: 44,
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildEditorHeader(BuildContext context, int index) {
    final colors = Theme.of(context).colorScheme;
    final buttonStyle = IconButton.styleFrom(
      minimumSize: const Size.square(32),
      padding: EdgeInsets.zero,
      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
    );
    return Row(
      children: [
        Container(
          width: 8,
          height: 8,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            color: _bandColors[index % _bandColors.length],
          ),
        ),
        const SizedBox(width: 8),
        Expanded(
          child: Text(
            tr('plugins-band', {'number': index + 1}),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              color: colors.onSurface,
              fontSize: 13,
              fontWeight: FontWeight.w600,
            ),
          ),
        ),
        SizedBox(
          height: 24,
          child: FittedBox(
            child: headerSwitch(_section.specs.bands[index].active),
          ),
        ),
        const SizedBox(width: 4),
        IconButton(
          style: buttonStyle,
          icon: const Icon(Icons.refresh, size: 18),
          tooltip: tr('common-reset-default'),
          onPressed: () => _resetBand(index),
        ),
        IconButton(
          style: buttonStyle,
          icon: const Icon(Icons.close, size: 18),
          tooltip: tr('common-close'),
          onPressed: _closeEditor,
        ),
      ],
    );
  }

  Widget _buildBandStrip(int i) {
    final colors = Theme.of(context).colorScheme;
    final band = bands[i];
    final color = _bandColors[i % _bandColors.length];
    final specs = _section.specs.bands[i];

    // Find the live parameter (for current value/min/max) matching the
    // generated type/slope spec ids, falling back to the generated spec itself.
    plugin_api.UiPluginParameter? typeParam;
    plugin_api.UiPluginParameter? slopeParam;
    for (final p in parameters) {
      if (p.id == specs.type.id) typeParam = p;
      if (p.id == specs.slope.id) slopeParam = p;
    }
    typeParam ??= specs.type;
    slopeParam ??= specs.slope;

    final filterChoices = typeParam.choices;
    final slopeChoices = slopeParam.choices;

    return Container(
      key: _stripKeys[i],
      width: 120,
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 4),
      margin: const EdgeInsets.only(right: 8),
      decoration: BoxDecoration(
        color: i == _selectedNodeIndex
            ? colors.surfaceContainerHigh
            : colors.surfaceContainer.withValues(alpha: 0.5),
        borderRadius: AppRadius.circular(AppRadius.sm),
        border: Border.all(
          color: switch (band.active) {
            _ when i == _selectedNodeIndex => color,
            true => color.withAlpha(100),
            false => Colors.transparent,
          },
        ),
      ),
      child: SingleChildScrollView(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.center,
          mainAxisSize: MainAxisSize.min,
          children: [
            // Band Header + Active Toggle
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Container(
                      width: 6,
                      height: 6,
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        color: color,
                      ),
                    ),
                    const SizedBox(width: 3),
                    Text(
                      "B${i + 1}",
                      style: TextStyle(
                        color: band.active ? colors.onSurface : colors.outline,
                        fontSize: 9,
                        fontWeight: FontWeight.bold,
                      ),
                    ),
                  ],
                ),
                SizedBox(
                  width: 32,
                  height: 20,
                  child: FittedBox(
                    fit: BoxFit.contain,
                    child: Switch(
                      value: band.active,
                      materialTapTargetSize: MaterialTapTargetSize.shrinkWrap,
                      activeThumbColor: color,
                      onChanged: (val) =>
                          _updateBandParam(i, 3, val ? 1.0 : 0.0),
                    ),
                  ),
                ),
              ],
            ),

            // Type Dropdown
            SizedBox(
              height: 28,
              child: PopupMenuButton<int>(
                initialValue: band.filterType,
                padding: EdgeInsets.zero,
                color: colors.surfaceContainerHigh,
                onSelected: (val) => _updateBandParam(i, 4, val.toDouble()),
                itemBuilder: (context) => List.generate(
                  filterChoices.length,
                  (idx) => PopupMenuItem<int>(
                    value: idx,
                    height: 32,
                    child: Text(
                      filterChoices[idx],
                      style: TextStyle(color: colors.onSurface, fontSize: 9),
                    ),
                  ),
                ),
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        filterChoices.isNotEmpty &&
                                band.filterType < filterChoices.length
                            ? filterChoices[band.filterType]
                            : "",
                        style: TextStyle(
                          color: colors.onSurfaceVariant,
                          fontSize: 9,
                        ),
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    Icon(
                      Icons.arrow_drop_down,
                      size: 12,
                      color: colors.onSurfaceVariant,
                    ),
                  ],
                ),
              ),
            ),

            const SizedBox(height: 2),

            // Parameter controls
            _buildParamControl(
              tr('plugins-eq-frequency'),
              band.freq,
              specs.freq,
              (v) => _updateBandParam(i, 0, v),
              suffix: "Hz",
            ),
            _buildParamControl(
              tr('plugins-eq-gain'),
              band.gain,
              specs.gain,
              (v) => _updateBandParam(i, 1, v),
              suffix: "dB",
            ),
            _buildParamControl(
              "Q",
              band.q,
              specs.q,
              (v) => _updateBandParam(i, 2, v),
              suffix: "",
            ),

            // Slope dropdown
            const SizedBox(height: 4),
            SizedBox(
              height: 28,
              child: PopupMenuButton<int>(
                initialValue: band.order,
                padding: EdgeInsets.zero,
                color: colors.surfaceContainerHigh,
                onSelected: (val) => _updateBandParam(i, 5, val.toDouble()),
                itemBuilder: (context) => List.generate(
                  slopeChoices.length,
                  (idx) => PopupMenuItem<int>(
                    value: idx,
                    height: 32,
                    child: Text(
                      slopeChoices[idx],
                      style: TextStyle(color: colors.onSurface, fontSize: 9),
                    ),
                  ),
                ),
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        slopeChoices.isNotEmpty &&
                                band.order < slopeChoices.length
                            ? slopeChoices[band.order]
                            : "",
                        style: TextStyle(
                          color: colors.onSurfaceVariant,
                          fontSize: 9,
                        ),
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    Icon(
                      Icons.arrow_drop_down,
                      size: 12,
                      color: colors.onSurfaceVariant,
                    ),
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildMasterStrip() {
    final colors = Theme.of(context).colorScheme;
    plugin_api.UiPluginParameter? p;
    for (final param in parameters) {
      if (param.id == _section.specs.baseGain.id) {
        p = param;
        break;
      }
    }
    p ??= _section.specs.baseGain;

    return Container(
      width: 80,
      padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 8),
      child: Column(
        children: [
          FittedBox(
            fit: BoxFit.scaleDown,
            child: Text(
              tr('plugins-eq-master'),
              style: TextStyle(
                color: colors.onSurface,
                fontSize: 12,
                fontWeight: FontWeight.bold,
              ),
            ),
          ),
          const SizedBox(height: 8),
          Expanded(
            child: RotatedBox(
              quarterTurns: 3,
              child: DawFloatParam(
                paramId: p.id,
                name: 'Gain',
                value: p.value,
                min: p.min,
                max: p.max,
                defaultValue: p.defaultValue,
                step: p.step,
                suffix: "dB",
                onChanged: _updateMasterGain,
                target: resolveAutomationTarget(p.id),
              ),
            ),
          ),
          const SizedBox(height: 8),
          FittedBox(
            fit: BoxFit.scaleDown,
            child: Text(
              "${_section.masterGain.toStringAsFixed(1)} dB",
              style: TextStyle(color: colors.onSurfaceVariant, fontSize: 10),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildParamControl(
    String label,
    double val,
    UiPluginParameter spec,
    ValueChanged<double> onChanged, {
    String suffix = "",
  }) {
    plugin_api.UiPluginParameter? p;
    for (final param in parameters) {
      if (param.id == spec.id) {
        p = param;
        break;
      }
    }
    p ??= spec;

    return Padding(
      padding: const EdgeInsets.only(bottom: 6.0),
      child: DawFloatParam(
        paramId: p.id,
        name: label,
        value: val,
        min: p.min,
        max: p.max,
        defaultValue: p.defaultValue,
        step: p.step,
        suffix: suffix,
        onChanged: onChanged,
        target: resolveAutomationTarget(p.id),
        controlStyle: DawControlStyle.knob,
      ),
    );
  }
}

/// Custom graph painter to render the frequency response curve and interactable nodes
class _EqResponsePainter extends CustomPainter {
  final List<EqBand> bands;
  final List<Color> bandColors;
  final int? activeNodeIndex;
  final int? hoveredNodeIndex;
  final int? selectedNodeIndex;
  final Float32List? magnitudeBuffer;
  final Float32List? spectrumBuffer;

  /// Curves of the sections that are not shown, drawn thin.
  final List<({String label, Float32List? magnitude})> otherCurves;
  final Color otherColor;
  final Color gridColor;
  final Color axisColor;
  final Color spectrumColor;
  final Color responseColor;

  /// Background of the readout.
  final Color surfaceColor;
  final TextStyle? labelStyle;
  final TextStyle? nodeTextStyle;
  final TextStyle? readoutStyle;

  _EqResponsePainter({
    required this.bands,
    required this.bandColors,
    required this.activeNodeIndex,
    required this.hoveredNodeIndex,
    required this.selectedNodeIndex,
    required this.magnitudeBuffer,
    required this.spectrumBuffer,
    required this.otherCurves,
    required this.otherColor,
    required this.gridColor,
    required this.axisColor,
    required this.spectrumColor,
    required this.responseColor,
    required this.surfaceColor,
    required this.labelStyle,
    required this.nodeTextStyle,
    required this.readoutStyle,
  });

  List<Offset> _bufferToOffsets(
    Float32List buf,
    double w,
    double h,
    double Function(double db, double h) yMapper,
  ) {
    final pts = <Offset>[];
    for (int i = 0; i + 1 < buf.length; i += 2) {
      final freq = buf[i].toDouble();
      final db = buf[i + 1].toDouble();
      if (freq <= 0) continue;
      pts.add(Offset(_freqToX(freq, w), yMapper(db, h)));
    }
    return pts;
  }

  @override
  void paint(Canvas canvas, Size size) {
    final w = size.width;
    final h = size.height;

    _drawGrid(canvas, w, h);
    _drawZeroDbLine(canvas, w, h);

    if (spectrumBuffer != null && spectrumBuffer!.isNotEmpty) {
      _drawSpectrum(canvas, w, h);
    }

    for (final (:label, :magnitude) in otherCurves) {
      if (magnitude != null) _drawOtherCurve(canvas, w, h, label, magnitude);
    }

    if (magnitudeBuffer != null && magnitudeBuffer!.isNotEmpty) {
      _drawMagnitudeCurve(canvas, w, h);
    }

    _drawNodes(canvas, w, h);
  }

  void _drawGrid(Canvas canvas, double w, double h) {
    final gridPaint = Paint()
      ..color = gridColor
      ..strokeWidth = 1;
    final tp = TextPainter(textDirection: TextDirection.ltr);

    for (final f in [50.0, 100.0, 500.0, 1000.0, 5000.0, 10000.0]) {
      final x = _freqToX(f, w);
      canvas.drawLine(Offset(x, 0), Offset(x, h), gridPaint);

      tp.text = TextSpan(
        text: f >= 1000 ? '${f ~/ 1000}k' : '${f.toInt()}',
        style: labelStyle,
      );
      tp.layout();
      tp.paint(canvas, Offset(x + 2, h - 14));
    }
  }

  void _drawZeroDbLine(Canvas canvas, double w, double h) {
    canvas.drawLine(
      Offset(0, h / 2),
      Offset(w, h / 2),
      Paint()
        ..color = axisColor
        ..strokeWidth = 1,
    );
  }

  void _drawSpectrum(Canvas canvas, double w, double h) {
    double spectrumY(double db, double height) {
      const floor = -100.0;
      const ceil = 24.0;
      final norm = (db - floor) / (ceil - floor);
      return height - norm.clamp(0.0, 1.0) * height;
    }

    final pts = _bufferToOffsets(spectrumBuffer!, w, h, spectrumY);
    if (pts.isEmpty) return;

    final curvePath = _buildSmoothPath(pts);

    final fillPath = Path.from(curvePath)
      ..lineTo(w, h)
      ..lineTo(0, h)
      ..close();

    canvas.drawPath(
      fillPath,
      Paint()
        ..shader = OklchGradient.linear(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [
            spectrumColor.withValues(alpha: 0.47),
            spectrumColor.withValues(alpha: 0.08),
          ],
        ).createShader(Rect.fromLTWH(0, 0, w, h))
        ..style = PaintingStyle.fill,
    );

    canvas.drawPath(
      curvePath,
      Paint()
        ..color = spectrumColor.withValues(alpha: 0.59)
        ..strokeWidth = 1.0
        ..style = PaintingStyle.stroke
        ..isAntiAlias = true,
    );
  }

  void _drawOtherCurve(
    Canvas canvas,
    double w,
    double h,
    String label,
    Float32List magnitude,
  ) {
    final pts = _bufferToOffsets(
      magnitude,
      w,
      h,
      (db, height) => _gainToY(db.clamp(minGain, maxGain), height),
    );
    if (pts.isEmpty) return;

    canvas.drawPath(
      Path()..addPolygon(pts, false),
      Paint()
        ..color = otherColor
        ..strokeWidth = 1
        ..style = PaintingStyle.stroke,
    );
    paintGraphLabel(
      canvas,
      label,
      Offset(w - 8, pts.last.dy.clamp(16, h - 20) - 2),
      (labelStyle ?? const TextStyle()).copyWith(color: otherColor),
      anchor: Alignment.bottomRight,
    );
  }

  void _drawMagnitudeCurve(Canvas canvas, double w, double h) {
    double magnitudeY(double db, double height) =>
        _gainToY(db.clamp(minGain, maxGain), height);

    final pts = _bufferToOffsets(magnitudeBuffer!, w, h, magnitudeY);
    if (pts.isEmpty) return;

    final curvePath = _buildSmoothPath(pts);

    final fillPath = Path.from(curvePath)
      ..lineTo(w, h / 2)
      ..lineTo(0, h / 2)
      ..close();

    canvas.drawPath(
      fillPath,
      Paint()
        ..color = responseColor.withValues(alpha: 0.08)
        ..style = PaintingStyle.fill,
    );

    canvas.drawPath(
      curvePath,
      Paint()
        ..color = responseColor
        ..strokeWidth = 2
        ..style = PaintingStyle.stroke
        ..isAntiAlias = true,
    );
  }

  void _drawNodes(Canvas canvas, double w, double h) {
    // Bands that are switched off lie below the others.
    for (final isActive in const [false, true]) {
      for (final (i, band) in bands.indexed) {
        if (band.active == isActive) _drawNode(canvas, i, w, h);
      }
    }

    final read = activeNodeIndex ?? hoveredNodeIndex;
    if (read != null) _drawReadout(canvas, bands[read], w, h);
  }

  /// A band as a dot, or as a ring when it is switched off.
  void _drawNode(Canvas canvas, int i, double w, double h) {
    final band = bands[i];
    final at = Offset(_freqToX(band.freq, w), _gainToY(band.gain, h));
    final color = bandColors[i];
    final isDragging = activeNodeIndex == i;
    final isSelected = selectedNodeIndex == i;
    final radius = isDragging || isSelected || hoveredNodeIndex == i
        ? 8.0
        : 6.0;

    canvas.drawLine(
      at,
      Offset(at.dx, h / 2),
      Paint()
        ..color = color.withAlpha(isDragging || isSelected ? 150 : 50)
        ..strokeWidth = 1,
    );
    canvas.drawCircle(
      at,
      radius,
      Paint()..color = band.active ? color : surfaceColor,
    );
    canvas.drawCircle(
      at,
      radius,
      Paint()
        ..color = band.active ? spectrumColor : color
        ..style = PaintingStyle.stroke
        ..strokeWidth = isSelected || !band.active ? 2 : 1,
    );
    if (isSelected) {
      canvas.drawCircle(
        at,
        radius + 4,
        Paint()
          ..color = color
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.5,
      );
    }
    paintGraphLabel(
      canvas,
      '${i + 1}',
      at,
      (nodeTextStyle ?? const TextStyle()).copyWith(
        color: band.active ? null : spectrumColor,
      ),
      anchor: Alignment.center,
    );
  }

  /// The values of [band], above it or below it where there is no room.
  void _drawReadout(Canvas canvas, EqBand band, double w, double h) {
    const padding = 6.0;
    const distance = 18.0;
    final text = TextPainter(
      text: TextSpan(
        text:
            '${formatHz(band.freq)}   ${formatDb(band.gain)}   '
            'Q ${formatNumber(band.q)}',
        style: readoutStyle,
      ),
      textDirection: TextDirection.ltr,
    )..layout();

    final width = text.width + 2 * padding;
    final height = text.height + padding;
    final y = _gainToY(band.gain, h);
    final above = y - distance - height;
    final box = Rect.fromLTWH(
      (_freqToX(band.freq, w) - width / 2).clamp(4, max(4, w - width - 4)),
      above >= 4 ? above : y + distance,
      width,
      height,
    );
    canvas.drawRRect(
      RRect.fromRectAndRadius(box, const Radius.circular(4)),
      Paint()..color = surfaceColor,
    );
    text.paint(canvas, box.topLeft + const Offset(padding, padding / 2));
    text.dispose();
  }

  /// The bands change in place, so they can't be compared.
  @override
  bool shouldRepaint(covariant _EqResponsePainter old) => true;
}

Path _buildSmoothPath(List<Offset> pts) {
  final path = Path();
  if (pts.isEmpty) return path;
  if (pts.length == 1) {
    path.addOval(Rect.fromCircle(center: pts[0], radius: 1));
    return path;
  }

  path.moveTo(pts[0].dx, pts[0].dy);

  Offset pAt(int i) {
    if (i < 0) return pts.first;
    if (i >= pts.length) return pts.last;
    return pts[i];
  }

  for (int i = 0; i < pts.length - 1; i++) {
    final p0 = pAt(i - 1);
    final p1 = pAt(i);
    final p2 = pAt(i + 1);
    final p3 = pAt(i + 2);

    final c1 = Offset(
      p1.dx + (p2.dx - p0.dx) / 6.0,
      p1.dy + (p2.dy - p0.dy) / 6.0,
    );
    final c2 = Offset(
      p2.dx - (p3.dx - p1.dx) / 6.0,
      p2.dy - (p3.dy - p1.dy) / 6.0,
    );

    path.cubicTo(c1.dx, c1.dy, c2.dx, c2.dy, p2.dx, p2.dy);
  }

  return path;
}
