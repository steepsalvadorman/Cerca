import '../domain/entities/category.dart';
import '../domain/entities/district.dart';
import '../domain/entities/doc_requirement.dart';
import '../domain/entities/timeline_step.dart';
import '../domain/entities/week_day.dart';

/// Fixed catalogs the app needs before talking to the backend: trades,
/// required documents, job timeline steps and week days.
///
/// This file used to carry the prototype's demo technicians, project
/// teams, offers, fee schedule, addresses and history, all with prices.
/// They were shown as if real (in Chilean pesos at first, GAP-95), so it
/// now holds no people and no money: those come only from the API
/// (docs/qa/vacios-mvp.md, MVP-20). `cerca_format_test.dart` keeps it
/// that way.
class CercaSeedData {
  CercaSeedData._();

  /// Must match the trade catalog the backend validates against
  /// (`TRADE_CATEGORIES` in `backend/src/shared/catalog.rs`).
  static const List<Category> categories = [
    Category(id: 'gasfiteria', label: 'Gasfitería', mono: 'GA'),
    Category(id: 'electricidad', label: 'Electricidad', mono: 'EL'),
    Category(id: 'carpinteria', label: 'Carpintería', mono: 'CA'),
    Category(id: 'pintura', label: 'Pintura', mono: 'PI'),
    Category(id: 'cerrajeria', label: 'Cerrajería', mono: 'CE'),
    Category(id: 'electrodomesticos', label: 'Electrodomésticos', shortLabel: 'Electrodom.', mono: 'ED'),
    Category(id: 'jardineria', label: 'Jardinería', mono: 'JA'),
    Category(id: 'climatizacion', label: 'Climatización', shortLabel: 'Climatiz.', mono: 'CL'),
  ];

  /// Where Cerca works: the 43 districts of Lima Metropolitana and the 7
  /// of Callao, sorted by name for pickers. Must match `DISTRICTS` in
  /// `backend/src/shared/catalog.rs`, which refuses any other slug
  /// (docs/qa/vacios-mvp.md, MVP-02).
  static final List<District> districts = List.unmodifiable(
    [..._districts]..sort((a, b) => fold(a.label).compareTo(fold(b.label))),
  );

  static const List<District> _districts = [
    District(id: 'ancon', label: 'Ancón'),
    District(id: 'ate', label: 'Ate'),
    District(id: 'barranco', label: 'Barranco'),
    District(id: 'brena', label: 'Breña'),
    District(id: 'carabayllo', label: 'Carabayllo'),
    District(id: 'chaclacayo', label: 'Chaclacayo'),
    District(id: 'chorrillos', label: 'Chorrillos'),
    District(id: 'cieneguilla', label: 'Cieneguilla'),
    District(id: 'comas', label: 'Comas'),
    District(id: 'el_agustino', label: 'El Agustino'),
    District(id: 'independencia', label: 'Independencia'),
    District(id: 'jesus_maria', label: 'Jesús María'),
    District(id: 'la_molina', label: 'La Molina'),
    District(id: 'la_victoria', label: 'La Victoria'),
    District(id: 'lima', label: 'Cercado de Lima'),
    District(id: 'lince', label: 'Lince'),
    District(id: 'los_olivos', label: 'Los Olivos'),
    District(id: 'lurigancho', label: 'Lurigancho-Chosica'),
    District(id: 'lurin', label: 'Lurín'),
    District(id: 'magdalena_del_mar', label: 'Magdalena del Mar'),
    District(id: 'miraflores', label: 'Miraflores'),
    District(id: 'pachacamac', label: 'Pachacámac'),
    District(id: 'pucusana', label: 'Pucusana'),
    District(id: 'pueblo_libre', label: 'Pueblo Libre'),
    District(id: 'puente_piedra', label: 'Puente Piedra'),
    District(id: 'punta_hermosa', label: 'Punta Hermosa'),
    District(id: 'punta_negra', label: 'Punta Negra'),
    District(id: 'rimac', label: 'Rímac'),
    District(id: 'san_bartolo', label: 'San Bartolo'),
    District(id: 'san_borja', label: 'San Borja'),
    District(id: 'san_isidro', label: 'San Isidro'),
    District(id: 'san_juan_de_lurigancho', label: 'San Juan de Lurigancho'),
    District(id: 'san_juan_de_miraflores', label: 'San Juan de Miraflores'),
    District(id: 'san_luis', label: 'San Luis'),
    District(id: 'san_martin_de_porres', label: 'San Martín de Porres'),
    District(id: 'san_miguel', label: 'San Miguel'),
    District(id: 'santa_anita', label: 'Santa Anita'),
    District(id: 'santa_maria_del_mar', label: 'Santa María del Mar'),
    District(id: 'santa_rosa', label: 'Santa Rosa'),
    District(id: 'santiago_de_surco', label: 'Santiago de Surco'),
    District(id: 'surquillo', label: 'Surquillo'),
    District(id: 'villa_el_salvador', label: 'Villa El Salvador'),
    District(id: 'villa_maria_del_triunfo', label: 'Villa María del Triunfo'),
    District(id: 'callao', label: 'Callao'),
    District(id: 'bellavista', label: 'Bellavista'),
    District(id: 'carmen_de_la_legua_reynoso', label: 'Carmen de la Legua-Reynoso'),
    District(id: 'la_perla', label: 'La Perla'),
    District(id: 'la_punta', label: 'La Punta'),
    District(id: 'ventanilla', label: 'Ventanilla'),
    District(id: 'mi_peru', label: 'Mi Perú'),
  ];

  /// Display name for a district slug, or `null` when there is none.
  /// An unknown slug is shown as is rather than hidden.
  static String? districtLabel(String? id) {
    if (id == null || id.isEmpty) return null;
    for (final district in _districts) {
      if (district.id == id) return district.label;
    }
    return id;
  }

  /// The district whose name matches [placeName], as the geocoder spells
  /// it ("Miraflores", "Santiago de Surco", "Jesus Maria", "Distrito de
  /// Breña"), or `null`. Accents, case and a leading "Distrito de" do not
  /// matter, so the address sheet can preselect the district from the map.
  static String? districtIdForPlace(String? placeName) {
    if (placeName == null) return null;
    var name = fold(placeName);
    for (final prefix in const ['distrito de ', 'provincia de ']) {
      if (name.startsWith(prefix)) name = name.substring(prefix.length);
    }
    if (name.isEmpty) return null;
    // "Surco" is how most people, and some geocoders, name Santiago de Surco.
    if (name == 'surco') return 'santiago_de_surco';
    for (final district in _districts) {
      if (fold(district.label) == name || district.id.replaceAll('_', ' ') == name) {
        return district.id;
      }
    }
    return null;
  }

  /// Lowercase, without accents and with single spaces: "Jesús  María"
  /// and "jesus maria" compare equal.
  static String fold(String value) {
    const from = 'áéíóúüñ';
    const to = 'aeiouun';
    final buffer = StringBuffer();
    for (final rune in value.toLowerCase().trim().runes) {
      final char = String.fromCharCode(rune);
      final index = from.indexOf(char);
      buffer.write(index >= 0 ? to[index] : (char == '-' ? ' ' : char));
    }
    return buffer.toString().replaceAll(RegExp(r'\s+'), ' ');
  }

  static const List<DocRequirement> docRequirements = [
    DocRequirement(key: 'cedula', label: 'Cédula de identidad', mono: 'CI'),
    DocRequirement(key: 'antecedentes', label: 'Certificado de antecedentes', mono: 'CA'),
    DocRequirement(key: 'especialidad', label: 'Certificado de especialidad', mono: 'CE'),
    DocRequirement(key: 'seguro', label: 'Seguro de responsabilidad (opcional)', mono: 'SR', mandatory: false),
  ];

  /// The documents that actually gate verification. The backend owns this
  /// list (`MANDATORY_DOCUMENT_KEYS`); `seguro` is optional and must never
  /// be counted toward progress, or a technician with all three required
  /// documents still reads "3 de 4".
  static List<DocRequirement> get mandatoryDocRequirements =>
      docRequirements.where((d) => d.mandatory).toList(growable: false);

  static const List<TimelineStepDef> timelineSteps = [
    TimelineStepDef(step: 0, label: 'Confirmado'),
    TimelineStepDef(step: 1, label: 'En camino'),
    TimelineStepDef(step: 2, label: 'En el trabajo'),
    TimelineStepDef(step: 3, label: 'Finalizado'),
  ];

  static const List<WeekDay> weekDays = [
    WeekDay(key: 'lun', label: 'Lun'),
    WeekDay(key: 'mar', label: 'Mar'),
    WeekDay(key: 'mie', label: 'Mié'),
    WeekDay(key: 'jue', label: 'Jue'),
    WeekDay(key: 'vie', label: 'Vie'),
    WeekDay(key: 'sab', label: 'Sáb'),
    WeekDay(key: 'dom', label: 'Dom'),
  ];
}
