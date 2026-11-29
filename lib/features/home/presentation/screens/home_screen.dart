import 'package:flutter/material.dart';
import 'package:flutter_map/flutter_map.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:geolocator/geolocator.dart';
import 'package:go_router/go_router.dart';
import 'package:latlong2/latlong.dart';

import '../../../../core/router/route_paths.dart';
import '../../../../core/theme/app_colors.dart';
import '../widgets/active_jobs_section.dart';
import '../../../auth/application/auth_controller.dart';
import '../../../cerca/application/cerca_controller.dart';
import '../../../cerca/application/cerca_seed_data.dart';
import '../../../cerca/domain/entities/category.dart';
import '../../../cerca/presentation/widgets/back_circle_button.dart';
import '../../../cerca/presentation/widgets/cerca_text_styles.dart';
import '../../../cerca/presentation/widgets/district_picker.dart';
import '../../../cerca/presentation/widgets/monogram_avatar.dart';
import '../../../cerca/presentation/widgets/trade_icon.dart';
import '../../../cerca/presentation/widgets/verified_badge.dart';
import '../../../technician/application/providers_controller.dart';
import '../../../technician/domain/technician.dart';

/// A provider shown on the map/list, reduced to the fields this screen
/// reads. Teams were the other kind until project jobs were retired
/// (docs/qa/vacios-mvp.md, MVP-04).
sealed class _Provider {
  const _Provider();

  int get id;
  String get name;
  String get mono;
  String get oficio;
  double get rating;
  /// Too few reviews for [rating] to mean anything (MVP-14).
  bool get isNew;
  String get priceLabel;

  /// District slugs the provider covers. There is no distance or map
  /// position: the backend stores districts, not coordinates (MVP-02).
  List<String> get districts;
}

class _TechnicianProvider extends _Provider {
  const _TechnicianProvider(this.value);
  final Technician value;

  @override
  int get id => value.id;
  @override
  String get name => value.name;
  @override
  String get mono => value.mono;
  @override
  String get oficio => value.oficio;
  @override
  double get rating => value.rating;
  @override
  bool get isNew => value.isNew;
  @override
  String get priceLabel => value.priceLabel;
  @override
  List<String> get districts => value.districts;
}

class HomeScreen extends ConsumerStatefulWidget {
  const HomeScreen({super.key});

  @override
  ConsumerState<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends ConsumerState<HomeScreen> {
  final _searchController = TextEditingController();
  String _query = '';

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final controller = ref.watch(cercaControllerProvider.notifier);
    const categories = CercaSeedData.categories;
    final userName = ref.watch(authControllerProvider).value?.user.name.trim().split(' ').first ?? '';
    final selectedCategory = ref.watch(selectedCategoryProvider);
    final selectedDistrict = ref.watch(selectedDistrictProvider);
    final providersAsync = ref.watch(providersControllerProvider);
    final providersPage = providersAsync.value;
    final List<_Provider> allProviders = providersPage == null
        ? const []
        : providersPage.technicians.map(_TechnicianProvider.new).toList();
    final providers = allProviders.where(_matchesSearch).toList();

    return Scaffold(
      backgroundColor: AppColors.cercaBackground,
      body: SafeArea(
        child: Stack(
          children: [
            Column(
              children: [
                Padding(
                  padding: const EdgeInsets.fromLTRB(20, 20, 20, 10),
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text('Hola, $userName', style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary)),
                            const SizedBox(height: 2),
                            Text('¿Qué necesitas hoy?', style: CercaText.lora(fontSize: 20)),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
                Expanded(
                  child: SingleChildScrollView(
                    padding: const EdgeInsets.fromLTRB(20, 6, 20, 90),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const ActiveJobsSection(),
                        TextField(
                          controller: _searchController,
                          onChanged: (value) => setState(() => _query = value),
                          textInputAction: TextInputAction.search,
                          decoration: InputDecoration(
                            hintText: 'Ej.: fuga, electricidad o cerradura',
                            hintStyle: CercaText.sora(fontSize: 13, color: AppColors.cercaTextMuted),
                            prefixIcon: const Icon(Icons.search_rounded, color: AppColors.cercaTextSecondary),
                            suffixIcon: _query.isEmpty
                                ? null
                                : IconButton(
                                    tooltip: 'Limpiar búsqueda',
                                    onPressed: () {
                                      _searchController.clear();
                                      setState(() => _query = '');
                                    },
                                    icon: const Icon(Icons.close_rounded),
                                  ),
                            filled: true,
                            fillColor: Colors.white,
                            contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
                            enabledBorder: OutlineInputBorder(
                              borderSide: const BorderSide(color: AppColors.cercaBorder),
                              borderRadius: BorderRadius.circular(14),
                            ),
                            focusedBorder: OutlineInputBorder(
                              borderSide: const BorderSide(color: AppColors.cercaPrimary, width: 1.5),
                              borderRadius: BorderRadius.circular(14),
                            ),
                          ),
                        ),
                        const SizedBox(height: 14),
                        SizedBox(
                          height: 84,
                          child: ListView.separated(
                            scrollDirection: Axis.horizontal,
                            itemCount: categories.length,
                            separatorBuilder: (_, _) => const SizedBox(width: 10),
                            itemBuilder: (context, i) => _CategoryChip(
                              category: categories[i],
                              active: selectedCategory == categories[i].id,
                              onTap: () =>
                                  ref.read(selectedCategoryProvider.notifier).toggle(categories[i].id),
                            ),
                          ),
                        ),
                        const SizedBox(height: 4),
                        _DistrictFilter(
                          district: selectedDistrict,
                          onPick: () async {
                            final picked = await showDistrictPicker(context, selected: selectedDistrict);
                            if (picked != null) ref.read(selectedDistrictProvider.notifier).select(picked);
                          },
                          onClear: () => ref.read(selectedDistrictProvider.notifier).clear(),
                        ),
                        const SizedBox(height: 12),
                        if (providersAsync.isLoading)
                          const Padding(
                            padding: EdgeInsets.symmetric(vertical: 40),
                            child: Center(child: CircularProgressIndicator()),
                          )
                        else if (providersAsync.hasError)
                          Padding(
                            padding: const EdgeInsets.symmetric(vertical: 24),
                            child: Text(
                              'No se pudieron cargar los técnicos. Desliza para reintentar.',
                              style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary),
                            ),
                          )
                        else ...[
                          const _MapPreview(),
                          const SizedBox(height: 18),
                          Row(
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            children: [
                              Flexible(
                                child: Text(
                                  selectedDistrict == null
                                      ? 'Técnicos verificados'
                                      : 'Atienden en ${CercaSeedData.districtLabel(selectedDistrict)}',
                                  overflow: TextOverflow.ellipsis,
                                  style: CercaText.sora(fontSize: 15, fontWeight: FontWeight.w600),
                                ),
                              ),
                              InkWell(
                                onTap: () => _showAllProviders(context, controller),
                                borderRadius: BorderRadius.circular(18),
                                child: Padding(
                                  padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
                                  child: Row(
                                    mainAxisSize: MainAxisSize.min,
                                    children: [
                                      Text(
                                        'Ver todos',
                                        style: CercaText.sora(
                                          fontSize: 12.5,
                                          fontWeight: FontWeight.w600,
                                          color: AppColors.cercaPrimary,
                                        ),
                                      ),
                                      const SizedBox(width: 3),
                                      const Icon(Icons.chevron_right_rounded, size: 17, color: AppColors.cercaPrimary),
                                    ],
                                  ),
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 10),
                          if (providers.isEmpty)
                            _EmptySearch(query: _query, district: selectedDistrict)
                          else
                            for (final p in providers)
                              _ProviderRow(provider: p, onTap: () => _select(context, controller, p)),
                        ],
                      ],
                    ),
                  ),
                ),
              ],
            ),
            Positioned(
                bottom: 20,
                right: 20,
                child: InkWell(
                  onTap: () => context.push(RoutePaths.jobMode),
                  borderRadius: BorderRadius.circular(30),
                  child: Container(
                    padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 13),
                    decoration: BoxDecoration(
                      color: AppColors.cercaPrimary,
                      borderRadius: BorderRadius.circular(30),
                      boxShadow: [
                        BoxShadow(color: AppColors.cercaPrimary.withValues(alpha: 0.35), blurRadius: 20, offset: const Offset(0, 8)),
                      ],
                    ),
                    child: Text(
                      '+ Solicitar servicio',
                      style: CercaText.sora(fontSize: 13.5, fontWeight: FontWeight.w600, color: Colors.white),
                    ),
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }

  void _select(BuildContext context, CercaController controller, _Provider provider) {
    controller.selectTech(provider.id);
    context.push(RoutePaths.providerProfile);
  }

  Future<List<_Provider>> _loadAllProviders() async {
    final page = await ref.read(technicianRepositoryProvider).getProviders();
    return page.technicians.map(_TechnicianProvider.new).toList();
  }

  void _showAllProviders(BuildContext context, CercaController controller) {
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (sheetContext) => _AllProvidersSheet(
        title: 'Todos los técnicos',
        providers: _loadAllProviders(),
        onSelect: (provider) {
          ref.read(selectedCategoryProvider.notifier).clear();
          ref.read(selectedDistrictProvider.notifier).clear();
          Navigator.of(sheetContext).pop();
          _select(context, controller, provider);
        },
      ),
    );
  }

  bool _matchesSearch(_Provider provider) {
    final query = _normalize(_query.trim());
    if (query.isEmpty) return true;
    final searchable = _normalize('${provider.name} ${provider.oficio} ${_problemTerms(provider.oficio)}');
    return query.split(RegExp(r'\s+')).every(searchable.contains);
  }

  String _problemTerms(String oficio) {
    final value = _normalize(oficio);
    if (value.contains('gasfit') || value.contains('agua')) {
      return 'fuga gotera tuberia cano grifo ducha bano lavadero desague agua';
    }
    if (value.contains('electric')) {
      return 'luz corriente enchufe interruptor cable corto circuito tablero';
    }
    if (value.contains('carpint')) return 'madera mueble puerta mesa silla armario';
    if (value.contains('pint')) return 'pared techo pintura mancha humedad acabado';
    if (value.contains('cerraj')) return 'llave cerradura chapa puerta candado apertura';
    if (value.contains('electrodom')) return 'lavadora refrigeradora cocina horno microondas artefacto';
    if (value.contains('jardin')) return 'jardin pasto planta poda arbol riego';
    if (value.contains('climat') || value.contains('aire')) return 'aire acondicionado frio calor ventilacion';
    if (value.contains('piscina')) return 'piscina agua bomba filtro mantenimiento';
    if (value.contains('pozo')) return 'pozo conexion tuberia agua excavacion';
    if (value.contains('tarrajeo') || value.contains('construccion')) {
      return 'pared muro cemento ladrillo obra remodelacion tarrajeo construccion';
    }
    return '';
  }

  String _normalize(String value) => value
      .toLowerCase()
      .replaceAll(RegExp('[áàä]'), 'a')
      .replaceAll(RegExp('[éèë]'), 'e')
      .replaceAll(RegExp('[íìï]'), 'i')
      .replaceAll(RegExp('[óòö]'), 'o')
      .replaceAll(RegExp('[úùü]'), 'u')
      .replaceAll('ñ', 'n');
}

class _AllProvidersSheet extends StatelessWidget {
  const _AllProvidersSheet({
    required this.title,
    required this.providers,
    required this.onSelect,
  });

  final String title;
  final Future<List<_Provider>> providers;
  final void Function(_Provider) onSelect;

  @override
  Widget build(BuildContext context) {
    return SafeArea(
      top: false,
      child: Container(
        constraints: BoxConstraints(maxHeight: MediaQuery.sizeOf(context).height * 0.78),
        padding: const EdgeInsets.fromLTRB(20, 10, 20, 16),
        decoration: const BoxDecoration(
          color: AppColors.cercaBackground,
          borderRadius: BorderRadius.vertical(top: Radius.circular(24)),
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: 38,
              height: 4,
              decoration: BoxDecoration(
                color: AppColors.cercaBorder,
                borderRadius: BorderRadius.circular(4),
              ),
            ),
            const SizedBox(height: 14),
            Row(
              children: [
                Expanded(child: Text(title, style: CercaText.lora(fontSize: 20))),
                IconButton(
                  tooltip: 'Cerrar',
                  onPressed: () => Navigator.of(context).pop(),
                  icon: const Icon(Icons.close_rounded),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Flexible(
              child: FutureBuilder<List<_Provider>>(
                future: providers,
                builder: (context, snapshot) {
                  if (snapshot.connectionState == ConnectionState.waiting) {
                    return const Center(child: CircularProgressIndicator());
                  }
                  if (snapshot.hasError) {
                    return Center(
                      child: Text(
                        'No se pudo cargar el listado completo.',
                        style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary),
                      ),
                    );
                  }
                  final items = snapshot.data ?? const <_Provider>[];
                  if (items.isEmpty) {
                    return Center(
                      child: Text(
                        'No hay profesionales disponibles por ahora.',
                        style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary),
                      ),
                    );
                  }
                  return ListView.builder(
                    shrinkWrap: true,
                    itemCount: items.length,
                    itemBuilder: (context, index) {
                      final provider = items[index];
                      return _ProviderRow(provider: provider, onTap: () => onSelect(provider));
                    },
                  );
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _EmptySearch extends StatelessWidget {
  const _EmptySearch({required this.query, this.district});

  final String query;
  final String? district;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: double.infinity,
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 24),
      decoration: BoxDecoration(
        color: Colors.white,
        border: Border.all(color: AppColors.cercaBorder),
        borderRadius: BorderRadius.circular(14),
      ),
      child: Column(
        children: [
          const Icon(Icons.search_off_rounded, color: AppColors.cercaTextSecondary, size: 28),
          const SizedBox(height: 8),
          Text(
            query.trim().isNotEmpty
                ? 'No encontramos resultados para “${query.trim()}”.'
                : district != null
                    ? 'Aún no hay técnicos verificados que atiendan en ${CercaSeedData.districtLabel(district)}.'
                    : 'No hay técnicos disponibles en esta especialidad.',
            textAlign: TextAlign.center,
            style: CercaText.sora(fontSize: 12.5, color: AppColors.cercaTextSecondary),
          ),
          const SizedBox(height: 4),
          Text(
            district != null && query.trim().isEmpty
                ? 'Prueba con otro distrito cercano o publica una licitación.'
                : 'Prueba con el oficio o describe el problema con menos palabras.',
            textAlign: TextAlign.center,
            style: CercaText.sora(fontSize: 11, color: AppColors.cercaTextMuted),
          ),
        ],
      ),
    );
  }
}

class _CategoryChip extends StatelessWidget {
  const _CategoryChip({
    required this.category,
    required this.active,
    required this.onTap,
  });

  final Category category;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: 64,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(14),
        child: Column(
          children: [
            Container(
              width: 46,
              height: 46,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: active ? AppColors.cercaPrimary : AppColors.cercaSurfaceTint,
                border: Border.all(color: active ? AppColors.cercaPrimary : const Color(0xFFEAD6D2)),
                borderRadius: BorderRadius.circular(14),
              ),
              child: TradeIcon(
                categoryId: category.id,
                color: active ? Colors.white : AppColors.cercaPrimary,
                size: 25,
              ),
            ),
            const SizedBox(height: 6),
            SizedBox(
              width: double.infinity,
              height: 14,
              child: FittedBox(
                fit: BoxFit.scaleDown,
                alignment: Alignment.center,
                child: Text(
                  category.shortLabel,
                  maxLines: 1,
                  softWrap: false,
                  style: CercaText.sora(
                    fontSize: 10.5,
                    color: active ? AppColors.cercaPrimary : AppColors.cercaTextSecondary,
                    fontWeight: active ? FontWeight.w700 : FontWeight.w400,
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// A map of where the person is. Technicians are not on it: the backend
/// knows which districts they cover, not where they are, and the pins it
/// used to show were placeholders (docs/qa/vacios-mvp.md, MVP-02).
class _MapPreview extends StatefulWidget {
  const _MapPreview();

  @override
  State<_MapPreview> createState() => _MapPreviewState();
}

class _MapPreviewState extends State<_MapPreview> {
  static const _limaCenter = LatLng(-12.075, -77.045);

  LatLng? _userLocation;

  /// Why there is no user pin yet, so the preview can offer the right
  /// action instead of firing the system permission dialog on arrival.
  _LocationBlock? _locationBlock;

  @override
  void initState() {
    super.initState();
    // Only use location that's already allowed; asking is left to the
    // "Usar mi ubicación" chip, where the person knows what it's for.
    _loadUserLocation(askPermission: false);
    // Coming back from system settings: pick up a newly granted permission
    // or switched-on location without needing another tap.
    _lifecycle = AppLifecycleListener(
      onResume: () {
        if (_locationBlock != null) _loadUserLocation(askPermission: false);
      },
    );
  }

  late final AppLifecycleListener _lifecycle;

  @override
  void dispose() {
    _lifecycle.dispose();
    super.dispose();
  }

  Future<void> _loadUserLocation({required bool askPermission}) async {
    try {
      if (!await Geolocator.isLocationServiceEnabled()) {
        if (askPermission) await Geolocator.openLocationSettings();
        if (mounted) setState(() => _locationBlock = _LocationBlock.serviceOff);
        return;
      }
      var permission = await Geolocator.checkPermission();
      if (permission == LocationPermission.denied && askPermission) {
        permission = await Geolocator.requestPermission();
      }
      if (permission == LocationPermission.deniedForever) {
        if (askPermission) await Geolocator.openAppSettings();
        if (mounted) setState(() => _locationBlock = _LocationBlock.blocked);
        return;
      }
      if (permission == LocationPermission.denied) {
        if (mounted) setState(() => _locationBlock = _LocationBlock.needsPermission);
        return;
      }
      if (mounted) setState(() => _locationBlock = null);
      // Neighbourhood-level accuracy is plenty to center the map, and unlike
      // `high` it doesn't trigger Google's extra "Location Accuracy" prompt.
      final position = await Geolocator.getCurrentPosition(
        locationSettings: const LocationSettings(accuracy: LocationAccuracy.medium),
      );
      if (mounted) {
        setState(() => _userLocation = LatLng(position.latitude, position.longitude));
      }
    } catch (_) {
      // The map still shows Lima without GPS.
    }
  }

  void _openFullMap() {
    // Root navigator: full screen, above the Inicio/Cuenta bottom bar.
    Navigator.of(context, rootNavigator: true).push(
      MaterialPageRoute<void>(
        builder: (_) => _FullMapScreen(userLocation: _userLocation),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    // The preview doesn't pan or zoom: inside the page's scroll view a drag
    // on it has to scroll the page, not move the map. The full, interactive
    // map is one tap away.
    return ClipRRect(
      borderRadius: BorderRadius.circular(16),
      child: SizedBox(
        height: 180,
        child: Stack(
          children: [
            _LocationMap(
              userLocation: _userLocation,
              interactive: false,
              onTapMap: _openFullMap,
            ),
            Positioned(
              top: 8,
              right: 8,
              child: Material(
                color: Colors.white,
                shape: const CircleBorder(),
                elevation: 2,
                child: IconButton(
                  onPressed: _openFullMap,
                  tooltip: 'Ver mapa completo',
                  visualDensity: VisualDensity.compact,
                  icon: const Icon(Icons.open_in_full_rounded, size: 18, color: AppColors.cercaPrimary),
                ),
              ),
            ),
            if (_locationBlock case final block?)
              Positioned(
                left: 8,
                bottom: 8,
                child: _UseLocationChip(
                  block: block,
                  onTap: () => _loadUserLocation(askPermission: true),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

enum _LocationBlock { needsPermission, blocked, serviceOff }

class _UseLocationChip extends StatelessWidget {
  const _UseLocationChip({required this.block, required this.onTap});

  final _LocationBlock block;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final label = switch (block) {
      _LocationBlock.needsPermission => 'Usar mi ubicación',
      _LocationBlock.blocked => 'Permitir ubicación en ajustes',
      _LocationBlock.serviceOff => 'Activar ubicación',
    };
    return Material(
      color: Colors.white,
      borderRadius: BorderRadius.circular(20),
      elevation: 2,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(20),
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Icon(Icons.my_location_rounded, size: 16, color: AppColors.cercaPrimary),
              const SizedBox(width: 6),
              Text(
                label,
                style: CercaText.sora(fontSize: 12, fontWeight: FontWeight.w600, color: AppColors.cercaPrimary),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _LocationMap extends StatelessWidget {
  const _LocationMap({
    required this.userLocation,
    required this.interactive,
    this.onTapMap,
  });

  final LatLng? userLocation;
  final bool interactive;
  final VoidCallback? onTapMap;

  @override
  Widget build(BuildContext context) {
    return FlutterMap(
      // Rebuilt when the fix arrives, so the map opens on the person
      // rather than on central Lima.
      key: ValueKey(userLocation),
      options: MapOptions(
        initialCenter: userLocation ?? _MapPreviewState._limaCenter,
        initialZoom: userLocation == null ? 11.5 : 14,
        minZoom: 9,
        maxZoom: 18,
        interactionOptions: InteractionOptions(
          flags: interactive ? InteractiveFlag.all & ~InteractiveFlag.rotate : InteractiveFlag.none,
        ),
        onTap: onTapMap == null ? null : (_, _) => onTapMap!(),
      ),
      children: [
        TileLayer(
          urlTemplate: 'https://tile.openstreetmap.org/{z}/{x}/{y}.png',
          userAgentPackageName: 'com.salvador.cerca',
        ),
        if (userLocation != null)
          MarkerLayer(
            markers: [
              Marker(
                point: userLocation!,
                width: 42,
                height: 42,
                child: Semantics(
                  label: 'Tu ubicación',
                  child: Container(
                    margin: const EdgeInsets.all(11),
                    decoration: BoxDecoration(
                      color: AppColors.cercaMapPin,
                      shape: BoxShape.circle,
                      border: Border.all(color: Colors.white, width: 3),
                      boxShadow: [
                        BoxShadow(
                          color: Colors.black.withValues(alpha: 0.25),
                          blurRadius: 7,
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            ],
          ),
        RichAttributionWidget(
          attributions: const [
            TextSourceAttribution('OpenStreetMap contributors'),
          ],
        ),
      ],
    );
  }
}

class _FullMapScreen extends StatelessWidget {
  const _FullMapScreen({required this.userLocation});

  final LatLng? userLocation;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Stack(
        children: [
          _LocationMap(userLocation: userLocation, interactive: true),
          SafeArea(
            child: Padding(
              padding: const EdgeInsets.all(16),
              child: BackCircleButton(onTap: () => Navigator.of(context).pop()),
            ),
          ),
        ],
      ),
    );
  }
}

class _ProviderRow extends StatelessWidget {
  const _ProviderRow({required this.provider, required this.onTap});
  final _Provider provider;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(14),
      child: Container(
        margin: const EdgeInsets.only(bottom: 10),
        padding: const EdgeInsets.all(12),
        decoration: BoxDecoration(
          color: Colors.white,
          border: Border.all(color: AppColors.cercaBorder),
          borderRadius: BorderRadius.circular(14),
        ),
        child: Row(
          children: [
            MonogramAvatar(text: provider.mono, fontSize: 15),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      Flexible(
                        child: Text(
                          provider.name,
                          overflow: TextOverflow.ellipsis,
                          style: CercaText.sora(fontSize: 14, fontWeight: FontWeight.w600),
                        ),
                      ),
                      const SizedBox(width: 6),
                      const VerifiedBadge(),
                    ],
                  ),
                  const SizedBox(height: 2),
                  Text.rich(
                    TextSpan(
                      style: CercaText.sora(fontSize: 12, color: AppColors.cercaTextSecondary),
                      children: [
                        TextSpan(text: [provider.oficio, ?_districtSummary(provider.districts)].join(' · ')),
                        const TextSpan(text: ' · '),
                        if (provider.isNew)
                          TextSpan(
                            text: 'Nuevo',
                            style: CercaText.sora(fontSize: 12, fontWeight: FontWeight.w600, color: AppColors.cercaPrimary),
                          )
                        else ...[
                          TextSpan(text: '★', style: CercaText.sora(fontSize: 12, color: AppColors.cercaStar)),
                          TextSpan(text: ' ${provider.rating}'),
                        ],
                      ],
                    ),
                  ),
                ],
              ),
            ),
            Text(provider.priceLabel, style: CercaText.sora(fontSize: 12.5, fontWeight: FontWeight.w600)),
          ],
        ),
      ),
    );
  }
}

/// "Miraflores", "Miraflores y Barranco" or "Miraflores +3", for a row that
/// has room for one line. `null` when the provider has not listed any.
String? _districtSummary(List<String> districts) {
  if (districts.isEmpty) return null;
  final first = CercaSeedData.districtLabel(districts.first)!;
  return switch (districts.length) {
    1 => first,
    2 => '$first y ${CercaSeedData.districtLabel(districts[1])}',
    _ => '$first +${districts.length - 1}',
  };
}

/// "En qué distrito" filter for the provider list. Set from the request
/// form, or picked here; cleared with its ×.
class _DistrictFilter extends StatelessWidget {
  const _DistrictFilter({required this.district, required this.onPick, required this.onClear});

  final String? district;
  final VoidCallback onPick;
  final VoidCallback onClear;

  @override
  Widget build(BuildContext context) {
    final label = CercaSeedData.districtLabel(district);
    return Align(
      alignment: Alignment.centerLeft,
      child: InputChip(
        avatar: const Icon(Icons.location_on_outlined, size: 18, color: AppColors.cercaPrimary),
        label: Text(
          label ?? 'Elegir distrito',
          style: CercaText.sora(fontSize: 12.5, fontWeight: FontWeight.w600, color: AppColors.cercaPrimary),
        ),
        selected: label != null,
        showCheckmark: false,
        selectedColor: AppColors.cercaSurfaceTint,
        backgroundColor: Colors.white,
        side: const BorderSide(color: AppColors.cercaBorder),
        onPressed: onPick,
        onDeleted: label == null ? null : onClear,
        deleteButtonTooltipMessage: 'Quitar distrito',
      ),
    );
  }
}
