// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'providers_controller.dart';

// **************************************************************************
// RiverpodGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, type=warning

@ProviderFor(technicianRepository)
final technicianRepositoryProvider = TechnicianRepositoryProvider._();

final class TechnicianRepositoryProvider
    extends
        $FunctionalProvider<
          TechnicianRepository,
          TechnicianRepository,
          TechnicianRepository
        >
    with $Provider<TechnicianRepository> {
  TechnicianRepositoryProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'technicianRepositoryProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$technicianRepositoryHash();

  @$internal
  @override
  $ProviderElement<TechnicianRepository> $createElement(
    $ProviderPointer pointer,
  ) => $ProviderElement(pointer);

  @override
  TechnicianRepository create(Ref ref) {
    return technicianRepository(ref);
  }

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(TechnicianRepository value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<TechnicianRepository>(value),
    );
  }
}

String _$technicianRepositoryHash() =>
    r'891b0ef8668d2836c6dc4135d8388246e17b01c2';

/// Which trade the home screen is filtered to, or `null` for all of
/// them. Its id matches `technician_profiles.categories` in the backend
/// (`gasfiteria`, `electricidad`, …).

@ProviderFor(SelectedCategory)
final selectedCategoryProvider = SelectedCategoryProvider._();

/// Which trade the home screen is filtered to, or `null` for all of
/// them. Its id matches `technician_profiles.categories` in the backend
/// (`gasfiteria`, `electricidad`, …).
final class SelectedCategoryProvider
    extends $NotifierProvider<SelectedCategory, String?> {
  /// Which trade the home screen is filtered to, or `null` for all of
  /// them. Its id matches `technician_profiles.categories` in the backend
  /// (`gasfiteria`, `electricidad`, …).
  SelectedCategoryProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'selectedCategoryProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$selectedCategoryHash();

  @$internal
  @override
  SelectedCategory create() => SelectedCategory();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(String? value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<String?>(value),
    );
  }
}

String _$selectedCategoryHash() => r'88fe1ecb073864527f62b7ba1b8ffc0300ca05bd';

/// Which trade the home screen is filtered to, or `null` for all of
/// them. Its id matches `technician_profiles.categories` in the backend
/// (`gasfiteria`, `electricidad`, …).

abstract class _$SelectedCategory extends $Notifier<String?> {
  String? build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<String?, String?>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<String?, String?>,
              String?,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}

/// Which district the home screen is limited to, or `null` for all.
/// Its id matches `technician_profiles.districts` in the backend
/// (`miraflores`, `san_isidro`, …), and it is set from the request form
/// so "Contactar directo" lists only technicians who cover the job's
/// district (docs/qa/vacios-mvp.md, MVP-02).

@ProviderFor(SelectedDistrict)
final selectedDistrictProvider = SelectedDistrictProvider._();

/// Which district the home screen is limited to, or `null` for all.
/// Its id matches `technician_profiles.districts` in the backend
/// (`miraflores`, `san_isidro`, …), and it is set from the request form
/// so "Contactar directo" lists only technicians who cover the job's
/// district (docs/qa/vacios-mvp.md, MVP-02).
final class SelectedDistrictProvider
    extends $NotifierProvider<SelectedDistrict, String?> {
  /// Which district the home screen is limited to, or `null` for all.
  /// Its id matches `technician_profiles.districts` in the backend
  /// (`miraflores`, `san_isidro`, …), and it is set from the request form
  /// so "Contactar directo" lists only technicians who cover the job's
  /// district (docs/qa/vacios-mvp.md, MVP-02).
  SelectedDistrictProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'selectedDistrictProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$selectedDistrictHash();

  @$internal
  @override
  SelectedDistrict create() => SelectedDistrict();

  /// {@macro riverpod.override_with_value}
  Override overrideWithValue(String? value) {
    return $ProviderOverride(
      origin: this,
      providerOverride: $SyncValueProvider<String?>(value),
    );
  }
}

String _$selectedDistrictHash() => r'7524ccabce76a86667f71dad4f94ac13ee7f93ec';

/// Which district the home screen is limited to, or `null` for all.
/// Its id matches `technician_profiles.districts` in the backend
/// (`miraflores`, `san_isidro`, …), and it is set from the request form
/// so "Contactar directo" lists only technicians who cover the job's
/// district (docs/qa/vacios-mvp.md, MVP-02).

abstract class _$SelectedDistrict extends $Notifier<String?> {
  String? build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<String?, String?>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<String?, String?>,
              String?,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}

/// Home screen's technician listing (`GET /providers`).

@ProviderFor(ProvidersController)
final providersControllerProvider = ProvidersControllerProvider._();

/// Home screen's technician listing (`GET /providers`).
final class ProvidersControllerProvider
    extends $AsyncNotifierProvider<ProvidersController, ProvidersPage> {
  /// Home screen's technician listing (`GET /providers`).
  ProvidersControllerProvider._()
    : super(
        from: null,
        argument: null,
        retry: null,
        name: r'providersControllerProvider',
        isAutoDispose: true,
        dependencies: null,
        $allTransitiveDependencies: null,
      );

  @override
  String debugGetCreateSourceHash() => _$providersControllerHash();

  @$internal
  @override
  ProvidersController create() => ProvidersController();
}

String _$providersControllerHash() =>
    r'52afea78a16ec8173545d75f74d74899c4f2b11a';

/// Home screen's technician listing (`GET /providers`).

abstract class _$ProvidersController extends $AsyncNotifier<ProvidersPage> {
  FutureOr<ProvidersPage> build();
  @$mustCallSuper
  @override
  WhenComplete runBuild() {
    final ref = this.ref as $Ref<AsyncValue<ProvidersPage>, ProvidersPage>;
    final element =
        ref.element
            as $ClassProviderElement<
              AnyNotifier<AsyncValue<ProvidersPage>, ProvidersPage>,
              AsyncValue<ProvidersPage>,
              Object?,
              Object?
            >;
    return element.handleCreate(ref, build);
  }
}
