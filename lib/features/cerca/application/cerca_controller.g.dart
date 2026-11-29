// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'cerca_controller.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning
/// UI selections shared across screens: which technician the client is
/// looking at, how offers are sorted, the rating being drafted, and the
/// technician's profile form.
///
/// This used to mirror the whole prototype state, including a fake
/// payment, a fee schedule, project teams and document statuses that
/// started out as "uploaded". None of it reached the backend; the real
/// values now come from the API (docs/qa/vacios-mvp.md, MVP-20).
///
/// Kept alive across navigation, so it must also be reset on sign-out.

@ProviderFor(CercaController)
final cercaControllerProvider = CercaControllerProvider._();

/// UI selections shared across screens: which technician the client is
/// looking at, how offers are sorted, the rating being drafted, and the
/// technician's profile form.
///
/// This used to mirror the whole prototype state, including a fake
/// payment, a fee schedule, project teams and document statuses that
/// started out as "uploaded". None of it reached the backend; the real
/// values now come from the API (docs/qa/vacios-mvp.md, MVP-20).
///
/// Kept alive across navigation, so it must also be reset on sign-out.
final class CercaControllerProvider
    extends $NotifierProvider<CercaController, CercaState> {
  /// UI selections shared across screens: which technician the client is
  /// looking at, how offers are sorted, the rating being drafted, and the
  /// technician's profile form.
  ///
  /// This used to mirror the whole prototype state, including a fake
  /// payment, a fee schedule, project teams and document statuses that
  /// started out as "uploaded". None of it reached the backend; the real
  /// values now come from the API (docs/qa/vacios-mvp.md, MVP-20).
  ///
  /// Kept alive across navigation, so it must also be reset on sign-out.
  CercaControllerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'cercaControllerProvider',
        isAutoDispose: false,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$cercaControllerHash();

  @$internal
  @override
  CercaController create() => CercaController();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(CercaState value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<CercaState>(value),
    );
  }
}

String _$cercaControllerHash() => r'336588b635712e7ab809594b40ee038e6a0fc538';

/// UI selections shared across screens: which technician the client is
/// looking at, how offers are sorted, the rating being drafted, and the
/// technician's profile form.
///
/// This used to mirror the whole prototype state, including a fake
/// payment, a fee schedule, project teams and document statuses that
/// started out as "uploaded". None of it reached the backend; the real
/// values now come from the API (docs/qa/vacios-mvp.md, MVP-20).
///
/// Kept alive across navigation, so it must also be reset on sign-out.

abstract class _$CercaController extends $Notifier<CercaState> {
  CercaState build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<CercaState, CercaState>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<CercaState, CercaState>,
              CercaState,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
