import 'package:flutter/material.dart';

import '../../../../core/theme/app_colors.dart';
import '../../application/cerca_seed_data.dart';
import '../../domain/entities/district.dart';
import 'cerca_text_styles.dart';

/// Asks for one district. Returns its slug, or `null` if dismissed.
Future<String?> showDistrictPicker(BuildContext context, {String? selected}) async {
  final result = await _showSheet(context, multiple: false, selected: {?selected});
  return result?.firstOrNull;
}

/// Asks for any number of districts. Returns the chosen slugs, or `null`
/// if dismissed (an empty set means the person cleared them all).
Future<Set<String>?> showDistrictMultiPicker(BuildContext context, {Set<String> selected = const {}}) =>
    _showSheet(context, multiple: true, selected: selected);

Future<Set<String>?> _showSheet(BuildContext context, {required bool multiple, required Set<String> selected}) =>
    showModalBottomSheet<Set<String>>(
      context: context,
      // Above the Inicio/Mensajes/Cuenta bar, which otherwise covers the
      // end of the list.
      useRootNavigator: true,
      isScrollControlled: true,
      useSafeArea: true,
      backgroundColor: Colors.white,
      shape: const RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(24))),
      builder: (_) => _DistrictSheet(multiple: multiple, initial: selected),
    );

class _DistrictSheet extends StatefulWidget {
  const _DistrictSheet({required this.multiple, required this.initial});

  final bool multiple;
  final Set<String> initial;

  @override
  State<_DistrictSheet> createState() => _DistrictSheetState();
}

class _DistrictSheetState extends State<_DistrictSheet> {
  late final Set<String> _selected = {...widget.initial};
  String _query = '';

  /// Accents and case do not matter: "jesus" finds "Jesús María".
  List<District> get _visible {
    final query = CercaSeedData.fold(_query);
    if (query.isEmpty) return CercaSeedData.districts;
    return CercaSeedData.districts.where((d) => CercaSeedData.fold(d.label).contains(query)).toList();
  }

  void _tap(String id) {
    if (!widget.multiple) {
      Navigator.of(context).pop({id});
      return;
    }
    setState(() => _selected.contains(id) ? _selected.remove(id) : _selected.add(id));
  }

  @override
  Widget build(BuildContext context) {
    final visible = _visible;
    return SizedBox(
      height: MediaQuery.sizeOf(context).height * .85,
      child: Padding(
        padding: EdgeInsets.fromLTRB(20, 12, 20, 16 + MediaQuery.viewInsetsOf(context).bottom),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    widget.multiple ? 'Distritos que atiendes' : 'Distrito',
                    style: CercaText.sora(fontSize: 17, fontWeight: FontWeight.w700),
                  ),
                ),
                IconButton(
                  tooltip: 'Cerrar',
                  onPressed: () => Navigator.of(context).pop(),
                  icon: const Icon(Icons.close_rounded),
                ),
              ],
            ),
            if (widget.multiple)
              Text(
                'Solo verás solicitudes de estos distritos.',
                style: CercaText.sora(fontSize: 12, color: AppColors.cercaTextSecondary),
              ),
            const SizedBox(height: 10),
            TextField(
              autofocus: false,
              onChanged: (value) => setState(() => _query = value),
              textInputAction: TextInputAction.search,
              decoration: InputDecoration(
                hintText: 'Buscar distrito',
                prefixIcon: const Icon(Icons.search_rounded),
                border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
              ),
            ),
            const SizedBox(height: 8),
            Expanded(
              child: visible.isEmpty
                  ? Center(
                      child: Text(
                        'Cerca aún no llega a ese distrito.',
                        style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary),
                      ),
                    )
                  : ListView.builder(
                      itemCount: visible.length,
                      itemBuilder: (context, i) {
                        final district = visible[i];
                        final selected = _selected.contains(district.id);
                        return ListTile(
                          contentPadding: EdgeInsets.zero,
                          title: Text(district.label, style: CercaText.sora(fontSize: 14)),
                          trailing: widget.multiple
                              ? Checkbox(value: selected, onChanged: (_) => _tap(district.id))
                              : (selected ? const Icon(Icons.check_rounded, color: AppColors.cercaPrimary) : null),
                          onTap: () => _tap(district.id),
                        );
                      },
                    ),
            ),
            if (widget.multiple) ...[
              const SizedBox(height: 8),
              SizedBox(
                width: double.infinity,
                child: FilledButton(
                  onPressed: () => Navigator.of(context).pop(_selected),
                  child: Text(_selected.isEmpty ? 'Listo' : 'Listo (${_selected.length})'),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// A form row that shows the chosen district and opens the picker.
class DistrictField extends StatelessWidget {
  const DistrictField({
    super.key,
    required this.value,
    required this.onChanged,
    this.errorText,
    this.label = 'Distrito',
  });

  final String? value;
  final ValueChanged<String> onChanged;
  final String? errorText;
  final String label;

  @override
  Widget build(BuildContext context) {
    final districtLabel = CercaSeedData.districtLabel(value);
    return InkWell(
      borderRadius: BorderRadius.circular(14),
      onTap: () async {
        final picked = await showDistrictPicker(context, selected: value);
        if (picked != null) onChanged(picked);
      },
      child: InputDecorator(
        isEmpty: districtLabel == null,
        decoration: InputDecoration(
          labelText: label,
          hintText: 'Elige el distrito',
          errorText: errorText,
          prefixIcon: const Icon(Icons.location_city_outlined),
          suffixIcon: const Icon(Icons.expand_more_rounded),
          border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
        ),
        child: districtLabel == null ? null : Text(districtLabel, style: CercaText.sora(fontSize: 14)),
      ),
    );
  }
}
