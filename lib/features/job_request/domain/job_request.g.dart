// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'job_request.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_JobRequest _$JobRequestFromJson(Map<String, dynamic> json) => _JobRequest(
  id: json['id'] as String,
  clientId: json['client_id'] as String?,
  technicianProfileId: (json['technician_profile_id'] as num?)?.toInt(),
  techTeamId: (json['tech_team_id'] as num?)?.toInt(),
  jobKind: json['job_kind'] as String,
  status: json['status'] as String,
  timelineStep: (json['timeline_step'] as num?)?.toInt() ?? 0,
  feeType: json['fee_type'] as String? ?? '',
  feeAmount: (json['fee_amount'] as num?)?.toInt() ?? 0,
  feePaid: json['fee_paid'] as bool? ?? false,
  paymentMethod: json['payment_method'] as String?,
  paymentDone: json['payment_done'] as bool? ?? false,
  mobilityIncluded: json['mobility_included'] as bool? ?? false,
  agreedPrice: (json['agreed_price'] as num?)?.toInt(),
  agreedEta: json['agreed_eta'] as String?,
  rating: (json['rating'] as num?)?.toInt(),
  title: json['title'] as String?,
  address: json['address'] as String?,
  category: json['category'] as String?,
  district: json['district'] as String?,
  comment: json['comment'] as String?,
  cancellationReason: json['cancellation_reason'] as String?,
  technicianPhone: json['technician_phone'] as String?,
  createdAt: json['created_at'] as String,
);

Map<String, dynamic> _$JobRequestToJson(_JobRequest instance) =>
    <String, dynamic>{
      'id': instance.id,
      'client_id': instance.clientId,
      'technician_profile_id': instance.technicianProfileId,
      'tech_team_id': instance.techTeamId,
      'job_kind': instance.jobKind,
      'status': instance.status,
      'timeline_step': instance.timelineStep,
      'fee_type': instance.feeType,
      'fee_amount': instance.feeAmount,
      'fee_paid': instance.feePaid,
      'payment_method': instance.paymentMethod,
      'payment_done': instance.paymentDone,
      'mobility_included': instance.mobilityIncluded,
      'agreed_price': instance.agreedPrice,
      'agreed_eta': instance.agreedEta,
      'rating': instance.rating,
      'title': instance.title,
      'address': instance.address,
      'category': instance.category,
      'district': instance.district,
      'comment': instance.comment,
      'cancellation_reason': instance.cancellationReason,
      'technician_phone': instance.technicianPhone,
      'created_at': instance.createdAt,
    };
