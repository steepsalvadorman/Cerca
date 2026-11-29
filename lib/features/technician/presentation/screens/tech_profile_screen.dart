import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../../core/network/api_exception.dart';
import '../../../../core/router/route_paths.dart';
import '../../../../core/theme/app_colors.dart';
import '../../../account/presentation/account_settings_section.dart';
import '../../../auth/application/auth_controller.dart';
import '../../../cerca/application/cerca_controller.dart';
import '../../../cerca/application/cerca_seed_data.dart';
import '../../../cerca/presentation/widgets/cerca_header.dart';
import '../../../cerca/presentation/widgets/cerca_text_styles.dart';
import '../../../cerca/presentation/widgets/district_picker.dart';
import '../../../cerca/presentation/widgets/monogram_avatar.dart';
import '../../../cerca/presentation/widgets/primary_action_button.dart';
import '../../application/tech_profile_controller.dart';

class TechProfileScreen extends ConsumerStatefulWidget {
  const TechProfileScreen({super.key});

  @override
  ConsumerState<TechProfileScreen> createState() => _TechProfileScreenState();
}

class _TechProfileScreenState extends ConsumerState<TechProfileScreen> {
  final _oficioController = TextEditingController();
  final _priceController = TextEditingController();
  final _phoneController = TextEditingController();
  bool _prefilled = false;
  bool _saved = false;

  @override
  void dispose() {
    _oficioController.dispose();
    _priceController.dispose();
    _phoneController.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final cercaState = ref.read(cercaControllerProvider);
    if (_oficioController.text.trim().isEmpty ||
        _priceController.text.trim().isEmpty ||
        _phoneController.text.trim().isEmpty ||
        cercaState.techCategories.isEmpty ||
        cercaState.techDistricts.isEmpty ||
        cercaState.availableDays.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(
          content: Text('Completa oficio, tarifa, celular, categorías, al menos un distrito y un día disponible.'),
        ),
      );
      return;
    }
    await ref.read(techProfileControllerProvider.notifier).save(
          oficio: _oficioController.text.trim(),
          priceLabel: _priceController.text.trim(),
          coverageKm: cercaState.coverageKm,
          availableDays: cercaState.availableDays.toList(),
          categories: cercaState.techCategories.toList(),
          districts: cercaState.techDistricts.toList(),
          phone: _phoneController.text.trim(),
        );
    if (!mounted) return;

    final result = ref.read(techProfileControllerProvider);
    result.whenOrNull(
      data: (_) => setState(() => _saved = true),
      error: (error, _) {
        final message = error is ApiException ? error.message : 'No se pudo guardar tu perfil.';
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message)));
      },
    );
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(cercaControllerProvider);
    final controller = ref.watch(cercaControllerProvider.notifier);
    final profileAsync = ref.watch(techProfileControllerProvider);
    final userName = ref.watch(authControllerProvider).value?.user.name.trim() ?? '';

    final profile = profileAsync.value;
    if (profile != null && !_prefilled) {
      _prefilled = true;
      _oficioController.text = profile.oficio;
      _priceController.text = profile.priceLabel;
      _phoneController.text = _localNumber(profile.phone);
      WidgetsBinding.instance.addPostFrameCallback((_) {
        for (final c in profile.categories) {
          if (!state.techCategories.contains(c)) controller.toggleTechCategory(c);
        }
        for (final c in state.techCategories.toList()) {
          if (!profile.categories.contains(c)) controller.toggleTechCategory(c);
        }
        controller.setCoverageKm(profile.coverageKm);
        controller.setTechDistricts(profile.districts.toSet());
        for (final d in profile.availableDays) {
          if (!state.availableDays.contains(d)) controller.toggleDay(d);
        }
        for (final d in state.availableDays.toList()) {
          if (!profile.availableDays.contains(d)) controller.toggleDay(d);
        }
      });
    }

    return Scaffold(
      backgroundColor: Colors.white,
      body: SafeArea(
        child: Column(
          children: [
            const CercaHeader(title: 'Mi perfil'),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(20, 6, 20, 20),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        MonogramAvatar(text: userName.isEmpty ? '?' : userName[0].toUpperCase(), size: 56, borderRadius: 16, fontSize: 18),
                        const SizedBox(width: 12),
                        Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(userName, style: CercaText.sora(fontSize: 15, fontWeight: FontWeight.w600)),
                            const SizedBox(height: 2),
                            Text('Cambiar foto', style: CercaText.sora(fontSize: 12, fontWeight: FontWeight.w600, color: AppColors.cercaPrimary)),
                          ],
                        ),
                      ],
                    ),
                    const SizedBox(height: 18),
                    Container(
                      width: double.infinity,
                      padding: const EdgeInsets.all(12),
                      decoration: BoxDecoration(
                        color: AppColors.cercaBackground,
                        borderRadius: BorderRadius.circular(12),
                      ),
                      child: Text(
                        'Tú completas tu especialidad, cobertura y disponibilidad. Cerca genera la calificación, las reseñas y el estado de verificación.',
                        style: CercaText.sora(fontSize: 11.5, color: AppColors.cercaTextSecondary, height: 1.4),
                      ),
                    ),
                    const SizedBox(height: 16),
                    _FieldLabel('Nombre'),
                    _ReadonlyField(userName),
                    const SizedBox(height: 14),
                    _FieldLabel('Oficio principal'),
                    TextField(
                      controller: _oficioController,
                      style: CercaText.sora(fontSize: 13.5),
                      decoration: InputDecoration(
                        hintText: 'Ej: Gasfitero',
                        filled: true,
                        fillColor: Colors.white,
                        contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: AppColors.cercaBorder)),
                        enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: AppColors.cercaBorder)),
                      ),
                    ),
                    const SizedBox(height: 14),
                    _FieldLabel('Tarifa referencial'),
                    TextField(
                      controller: _priceController,
                      style: CercaText.sora(fontSize: 13.5),
                      decoration: InputDecoration(
                        hintText: 'Ej: Desde S/ 70',
                        filled: true,
                        fillColor: Colors.white,
                        contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: AppColors.cercaBorder)),
                        enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: AppColors.cercaBorder)),
                      ),
                    ),
                    const SizedBox(height: 14),
                    _FieldLabel('Celular'),
                    TextField(
                      controller: _phoneController,
                      keyboardType: TextInputType.phone,
                      style: CercaText.sora(fontSize: 13.5),
                      decoration: InputDecoration(
                        hintText: 'Ej: 987 654 321',
                        prefixText: '+51 ',
                        helperText: 'Solo lo ve el cliente de un trabajo que estás atendiendo.',
                        filled: true,
                        fillColor: Colors.white,
                        contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
                        border: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: AppColors.cercaBorder)),
                        enabledBorder: OutlineInputBorder(borderRadius: BorderRadius.circular(12), borderSide: const BorderSide(color: AppColors.cercaBorder)),
                      ),
                    ),
                    const SizedBox(height: 14),
                    _FieldLabel('Categorías que ofreces'),
                    const SizedBox(height: 8),
                    Wrap(
                      spacing: 8,
                      runSpacing: 8,
                      children: [
                        for (final c in CercaSeedData.categories)
                          _Chip(
                            label: c.label,
                            active: state.techCategories.contains(c.id),
                            onTap: () => controller.toggleTechCategory(c.id),
                          ),
                      ],
                    ),
                    const SizedBox(height: 16),
                    // Replaces the coverage radius: no query ever used it,
                    // and the bidding feed and the client's search now
                    // match on districts (docs/qa/vacios-mvp.md, MVP-02).
                    _FieldLabel('Distritos que atiendes'),
                    const SizedBox(height: 8),
                    _DistrictsSelector(
                      districts: state.techDistricts,
                      onEdit: () async {
                        final picked = await showDistrictMultiPicker(context, selected: state.techDistricts);
                        if (picked != null) controller.setTechDistricts(picked);
                      },
                    ),
                    const SizedBox(height: 16),
                    _FieldLabel('Disponibilidad'),
                    const SizedBox(height: 8),
                    Row(
                      children: [
                        for (final d in CercaSeedData.weekDays)
                          Expanded(
                            child: Padding(
                              padding: const EdgeInsets.only(right: 6),
                              child: _DayChip(
                                label: d.label,
                                active: state.availableDays.contains(d.key),
                                onTap: () => controller.toggleDay(d.key),
                              ),
                            ),
                          ),
                      ],
                    ),
                    const SizedBox(height: 18),
                    InkWell(
                      onTap: () => context.push(RoutePaths.techDocs),
                      borderRadius: BorderRadius.circular(12),
                      child: Container(
                        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 13),
                        decoration: BoxDecoration(
                          color: Colors.white,
                          border: Border.all(color: AppColors.cercaBorder),
                          borderRadius: BorderRadius.circular(12),
                        ),
                        child: Row(
                          children: [
                            Expanded(
                              child: Text('Documentación y verificación', style: CercaText.sora(fontSize: 13, fontWeight: FontWeight.w600)),
                            ),
                            Text('›', style: CercaText.sora(fontSize: 14, color: AppColors.cercaTextMuted)),
                          ],
                        ),
                      ),
                    ),
                    if (_saved) ...[
                      const SizedBox(height: 12),
                      Container(
                        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
                        decoration: BoxDecoration(
                          color: AppColors.cercaSuccessBg,
                          border: Border.all(color: AppColors.cercaSuccessBorder),
                          borderRadius: BorderRadius.circular(12),
                        ),
                        child: Text(
                          '✓ Cambios guardados correctamente.',
                          style: CercaText.sora(fontSize: 12.5, color: AppColors.cercaSuccessText),
                        ),
                      ),
                      const SizedBox(height: 10),
                      InkWell(
                        onTap: () => context.push(RoutePaths.techDocs),
                        borderRadius: BorderRadius.circular(12),
                        child: Container(
                          width: double.infinity,
                          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
                          alignment: Alignment.center,
                          decoration: BoxDecoration(
                            borderRadius: BorderRadius.circular(12),
                            border: Border.all(color: AppColors.cercaPrimary),
                          ),
                          child: Text('Continuar con la verificación →', style: CercaText.sora(fontSize: 12.5, fontWeight: FontWeight.w600, color: AppColors.cercaPrimary)),
                        ),
                      ),
                    ],
                    const SizedBox(height: 20),
                    const AccountSettingsSection(),
                    const SizedBox(height: 10),
                    Center(
                      child: InkWell(
                        onTap: () async {
                          await ref.read(authControllerProvider.notifier).logout();
                          if (context.mounted) context.go(RoutePaths.login);
                        },
                        child: Padding(
                          padding: const EdgeInsets.all(12),
                          child: Text('Cerrar sesión', style: CercaText.sora(fontSize: 12.5, fontWeight: FontWeight.w600, color: AppColors.cercaTextMuted)),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            ),
            PrimaryActionButton(
              label: profileAsync.isLoading ? 'Guardando…' : 'Guardar cambios',
              enabled: !profileAsync.isLoading,
              onTap: _save,
            ),
          ],
        ),
      ),
    );
  }
}

class _FieldLabel extends StatelessWidget {
  const _FieldLabel(this.text);
  final String text;

  @override
  Widget build(BuildContext context) {
    return Text(
      text.toUpperCase(),
      style: CercaText.sora(fontSize: 11.5, fontWeight: FontWeight.w700, color: AppColors.cercaTextSecondary),
    );
  }
}

class _ReadonlyField extends StatelessWidget {
  const _ReadonlyField(this.value);
  final String value;

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: const EdgeInsets.only(top: 6),
      width: double.infinity,
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 12),
      decoration: BoxDecoration(
        color: Colors.white,
        border: Border.all(color: AppColors.cercaBorder),
        borderRadius: BorderRadius.circular(12),
      ),
      child: Text(value, style: CercaText.sora(fontSize: 13.5)),
    );
  }
}

class _Chip extends StatelessWidget {
  const _Chip({required this.label, required this.active, required this.onTap});
  final String label;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(20),
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 13, vertical: 7),
        decoration: BoxDecoration(
          color: active ? AppColors.cercaPrimary : Colors.white,
          border: Border.all(color: active ? AppColors.cercaPrimary : AppColors.cercaBorder),
          borderRadius: BorderRadius.circular(20),
        ),
        child: Text(
          label,
          style: CercaText.sora(fontSize: 12, fontWeight: FontWeight.w600, color: active ? Colors.white : AppColors.cercaTextPrimary),
        ),
      ),
    );
  }
}

class _DayChip extends StatelessWidget {
  const _DayChip({required this.label, required this.active, required this.onTap});
  final String label;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(10),
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: 9),
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: active ? AppColors.cercaPrimary : Colors.white,
          border: Border.all(color: active ? AppColors.cercaPrimary : AppColors.cercaBorder),
          borderRadius: BorderRadius.circular(10),
        ),
        child: Text(
          label,
          style: CercaText.sora(fontSize: 11.5, fontWeight: FontWeight.w600, color: active ? Colors.white : AppColors.cercaTextPrimary),
        ),
      ),
    );
  }
}

/// The chosen districts as chips, plus the button that opens the picker.
class _DistrictsSelector extends StatelessWidget {
  const _DistrictsSelector({required this.districts, required this.onEdit});

  final Set<String> districts;
  final VoidCallback onEdit;

  @override
  Widget build(BuildContext context) {
    final sorted = CercaSeedData.districts.where((d) => districts.contains(d.id)).toList();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (sorted.isEmpty)
          Text(
            'Aún no elegiste distritos: sin ellos no recibirás solicitudes.',
            style: CercaText.sora(fontSize: 12, color: AppColors.cercaDangerText),
          )
        else
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              for (final d in sorted) _Chip(label: d.label, active: true, onTap: onEdit),
            ],
          ),
        const SizedBox(height: 8),
        TextButton.icon(
          onPressed: onEdit,
          icon: const Icon(Icons.edit_location_alt_outlined, size: 18),
          label: Text(sorted.isEmpty ? 'Elegir distritos' : 'Cambiar distritos'),
        ),
      ],
    );
  }
}

/// "+51987654321" → "987 654 321", for the field that already shows the
/// "+51 " prefix. The backend normalises whatever is typed.
String _localNumber(String? phone) {
  if (phone == null) return '';
  final local = phone.startsWith('+51') ? phone.substring(3) : phone;
  if (local.length != 9) return local;
  return '${local.substring(0, 3)} ${local.substring(3, 6)} ${local.substring(6)}';
}
