// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'technician.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Technician _$TechnicianFromJson(Map<String, dynamic> json) => _Technician(
  id: (json['id'] as num).toInt(),
  name: json['name'] as String,
  mono: json['mono'] as String,
  oficio: json['oficio'] as String,
  rating: (json['rating'] as num).toDouble(),
  reviews: (json['reviews'] as num).toInt(),
  priceLabel: json['price_label'] as String,
  coverageKm: (json['coverage_km'] as num).toInt(),
  availableDays: (json['available_days'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  categories: (json['categories'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  districts:
      (json['districts'] as List<dynamic>?)?.map((e) => e as String).toList() ??
      const <String>[],
  phone: json['phone'] as String?,
  isVerified: json['is_verified'] as bool,
);

Map<String, dynamic> _$TechnicianToJson(_Technician instance) =>
    <String, dynamic>{
      'id': instance.id,
      'name': instance.name,
      'mono': instance.mono,
      'oficio': instance.oficio,
      'rating': instance.rating,
      'reviews': instance.reviews,
      'price_label': instance.priceLabel,
      'coverage_km': instance.coverageKm,
      'available_days': instance.availableDays,
      'categories': instance.categories,
      'districts': instance.districts,
      'phone': instance.phone,
      'is_verified': instance.isVerified,
    };
