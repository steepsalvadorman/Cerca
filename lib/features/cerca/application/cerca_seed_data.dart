import '../domain/entities/category.dart';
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
  /// (`TRADE_CATEGORIES` in `technician/interfaces/http/dto.rs`).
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
