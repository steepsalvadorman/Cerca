// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'job_request.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$JobRequest {

 String get id; String? get clientId; int? get technicianProfileId; int? get techTeamId; String get jobKind; String get status; int get timelineStep; String get feeType; int get feeAmount; bool get feePaid; String? get paymentMethod; bool get paymentDone; bool get mobilityIncluded; int? get agreedPrice;/// When the technician expects to arrive, in their words (MVP-12).
 String? get agreedEta; int? get rating; String? get title; String? get address;/// Trade slug (`CercaSeedData.categories`). `null` on jobs created
/// before trades were stored on their own.
 String? get category;/// District slug (`CercaSeedData.districts`). Also present in the
/// restricted view technicians get for open auctions: it says roughly
/// where the job is, without the address.
 String? get district; String? get comment;/// Why a cancelled job ended, in words for the client: their own note,
/// the technician withdrawing, or an expiry (MVP-09, MVP-11).
 String? get cancellationReason;/// The assigned technician's mobile. Only sent to the job's client,
/// only while the job is active.
 String? get technicianPhone; String get createdAt;
/// Create a copy of JobRequest
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$JobRequestCopyWith<JobRequest> get copyWith => _$JobRequestCopyWithImpl<JobRequest>(this as JobRequest, _$identity);

  /// Serializes this JobRequest to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is JobRequest&&(identical(other.id, id) || other.id == id)&&(identical(other.clientId, clientId) || other.clientId == clientId)&&(identical(other.technicianProfileId, technicianProfileId) || other.technicianProfileId == technicianProfileId)&&(identical(other.techTeamId, techTeamId) || other.techTeamId == techTeamId)&&(identical(other.jobKind, jobKind) || other.jobKind == jobKind)&&(identical(other.status, status) || other.status == status)&&(identical(other.timelineStep, timelineStep) || other.timelineStep == timelineStep)&&(identical(other.feeType, feeType) || other.feeType == feeType)&&(identical(other.feeAmount, feeAmount) || other.feeAmount == feeAmount)&&(identical(other.feePaid, feePaid) || other.feePaid == feePaid)&&(identical(other.paymentMethod, paymentMethod) || other.paymentMethod == paymentMethod)&&(identical(other.paymentDone, paymentDone) || other.paymentDone == paymentDone)&&(identical(other.mobilityIncluded, mobilityIncluded) || other.mobilityIncluded == mobilityIncluded)&&(identical(other.agreedPrice, agreedPrice) || other.agreedPrice == agreedPrice)&&(identical(other.agreedEta, agreedEta) || other.agreedEta == agreedEta)&&(identical(other.rating, rating) || other.rating == rating)&&(identical(other.title, title) || other.title == title)&&(identical(other.address, address) || other.address == address)&&(identical(other.category, category) || other.category == category)&&(identical(other.district, district) || other.district == district)&&(identical(other.comment, comment) || other.comment == comment)&&(identical(other.cancellationReason, cancellationReason) || other.cancellationReason == cancellationReason)&&(identical(other.technicianPhone, technicianPhone) || other.technicianPhone == technicianPhone)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode => Object.hashAll([runtimeType,id,clientId,technicianProfileId,techTeamId,jobKind,status,timelineStep,feeType,feeAmount,feePaid,paymentMethod,paymentDone,mobilityIncluded,agreedPrice,agreedEta,rating,title,address,category,district,comment,cancellationReason,technicianPhone,createdAt]);

@override
String toString() {
  return 'JobRequest(id: $id, clientId: $clientId, technicianProfileId: $technicianProfileId, techTeamId: $techTeamId, jobKind: $jobKind, status: $status, timelineStep: $timelineStep, feeType: $feeType, feeAmount: $feeAmount, feePaid: $feePaid, paymentMethod: $paymentMethod, paymentDone: $paymentDone, mobilityIncluded: $mobilityIncluded, agreedPrice: $agreedPrice, agreedEta: $agreedEta, rating: $rating, title: $title, address: $address, category: $category, district: $district, comment: $comment, cancellationReason: $cancellationReason, technicianPhone: $technicianPhone, createdAt: $createdAt)';
}


}

/// @nodoc
abstract mixin class $JobRequestCopyWith<$Res>  {
  factory $JobRequestCopyWith(JobRequest value, $Res Function(JobRequest) _then) = _$JobRequestCopyWithImpl;
@useResult
$Res call({
 String id, String? clientId, int? technicianProfileId, int? techTeamId, String jobKind, String status, int timelineStep, String feeType, int feeAmount, bool feePaid, String? paymentMethod, bool paymentDone, bool mobilityIncluded, int? agreedPrice, String? agreedEta, int? rating, String? title, String? address, String? category, String? district, String? comment, String? cancellationReason, String? technicianPhone, String createdAt
});




}
/// @nodoc
class _$JobRequestCopyWithImpl<$Res>
    implements $JobRequestCopyWith<$Res> {
  _$JobRequestCopyWithImpl(this._self, this._then);

  final JobRequest _self;
  final $Res Function(JobRequest) _then;

/// Create a copy of JobRequest
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? clientId = freezed,Object? technicianProfileId = freezed,Object? techTeamId = freezed,Object? jobKind = null,Object? status = null,Object? timelineStep = null,Object? feeType = null,Object? feeAmount = null,Object? feePaid = null,Object? paymentMethod = freezed,Object? paymentDone = null,Object? mobilityIncluded = null,Object? agreedPrice = freezed,Object? agreedEta = freezed,Object? rating = freezed,Object? title = freezed,Object? address = freezed,Object? category = freezed,Object? district = freezed,Object? comment = freezed,Object? cancellationReason = freezed,Object? technicianPhone = freezed,Object? createdAt = null,}) {
  return _then(_self.copyWith(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,clientId: freezed == clientId ? _self.clientId : clientId // ignore: cast_nullable_to_non_nullable
as String?,technicianProfileId: freezed == technicianProfileId ? _self.technicianProfileId : technicianProfileId // ignore: cast_nullable_to_non_nullable
as int?,techTeamId: freezed == techTeamId ? _self.techTeamId : techTeamId // ignore: cast_nullable_to_non_nullable
as int?,jobKind: null == jobKind ? _self.jobKind : jobKind // ignore: cast_nullable_to_non_nullable
as String,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as String,timelineStep: null == timelineStep ? _self.timelineStep : timelineStep // ignore: cast_nullable_to_non_nullable
as int,feeType: null == feeType ? _self.feeType : feeType // ignore: cast_nullable_to_non_nullable
as String,feeAmount: null == feeAmount ? _self.feeAmount : feeAmount // ignore: cast_nullable_to_non_nullable
as int,feePaid: null == feePaid ? _self.feePaid : feePaid // ignore: cast_nullable_to_non_nullable
as bool,paymentMethod: freezed == paymentMethod ? _self.paymentMethod : paymentMethod // ignore: cast_nullable_to_non_nullable
as String?,paymentDone: null == paymentDone ? _self.paymentDone : paymentDone // ignore: cast_nullable_to_non_nullable
as bool,mobilityIncluded: null == mobilityIncluded ? _self.mobilityIncluded : mobilityIncluded // ignore: cast_nullable_to_non_nullable
as bool,agreedPrice: freezed == agreedPrice ? _self.agreedPrice : agreedPrice // ignore: cast_nullable_to_non_nullable
as int?,agreedEta: freezed == agreedEta ? _self.agreedEta : agreedEta // ignore: cast_nullable_to_non_nullable
as String?,rating: freezed == rating ? _self.rating : rating // ignore: cast_nullable_to_non_nullable
as int?,title: freezed == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String?,address: freezed == address ? _self.address : address // ignore: cast_nullable_to_non_nullable
as String?,category: freezed == category ? _self.category : category // ignore: cast_nullable_to_non_nullable
as String?,district: freezed == district ? _self.district : district // ignore: cast_nullable_to_non_nullable
as String?,comment: freezed == comment ? _self.comment : comment // ignore: cast_nullable_to_non_nullable
as String?,cancellationReason: freezed == cancellationReason ? _self.cancellationReason : cancellationReason // ignore: cast_nullable_to_non_nullable
as String?,technicianPhone: freezed == technicianPhone ? _self.technicianPhone : technicianPhone // ignore: cast_nullable_to_non_nullable
as String?,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as String,
  ));
}

}


/// Adds pattern-matching-related methods to [JobRequest].
extension JobRequestPatterns on JobRequest {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _JobRequest value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _JobRequest() when $default != null:
return $default(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _JobRequest value)  $default,){
final _that = this;
switch (_that) {
case _JobRequest():
return $default(_that);case _:
  throw StateError('Unexpected subclass');

}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _JobRequest value)?  $default,){
final _that = this;
switch (_that) {
case _JobRequest() when $default != null:
return $default(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( String id,  String? clientId,  int? technicianProfileId,  int? techTeamId,  String jobKind,  String status,  int timelineStep,  String feeType,  int feeAmount,  bool feePaid,  String? paymentMethod,  bool paymentDone,  bool mobilityIncluded,  int? agreedPrice,  String? agreedEta,  int? rating,  String? title,  String? address,  String? category,  String? district,  String? comment,  String? cancellationReason,  String? technicianPhone,  String createdAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _JobRequest() when $default != null:
return $default(_that.id,_that.clientId,_that.technicianProfileId,_that.techTeamId,_that.jobKind,_that.status,_that.timelineStep,_that.feeType,_that.feeAmount,_that.feePaid,_that.paymentMethod,_that.paymentDone,_that.mobilityIncluded,_that.agreedPrice,_that.agreedEta,_that.rating,_that.title,_that.address,_that.category,_that.district,_that.comment,_that.cancellationReason,_that.technicianPhone,_that.createdAt);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( String id,  String? clientId,  int? technicianProfileId,  int? techTeamId,  String jobKind,  String status,  int timelineStep,  String feeType,  int feeAmount,  bool feePaid,  String? paymentMethod,  bool paymentDone,  bool mobilityIncluded,  int? agreedPrice,  String? agreedEta,  int? rating,  String? title,  String? address,  String? category,  String? district,  String? comment,  String? cancellationReason,  String? technicianPhone,  String createdAt)  $default,) {final _that = this;
switch (_that) {
case _JobRequest():
return $default(_that.id,_that.clientId,_that.technicianProfileId,_that.techTeamId,_that.jobKind,_that.status,_that.timelineStep,_that.feeType,_that.feeAmount,_that.feePaid,_that.paymentMethod,_that.paymentDone,_that.mobilityIncluded,_that.agreedPrice,_that.agreedEta,_that.rating,_that.title,_that.address,_that.category,_that.district,_that.comment,_that.cancellationReason,_that.technicianPhone,_that.createdAt);case _:
  throw StateError('Unexpected subclass');

}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( String id,  String? clientId,  int? technicianProfileId,  int? techTeamId,  String jobKind,  String status,  int timelineStep,  String feeType,  int feeAmount,  bool feePaid,  String? paymentMethod,  bool paymentDone,  bool mobilityIncluded,  int? agreedPrice,  String? agreedEta,  int? rating,  String? title,  String? address,  String? category,  String? district,  String? comment,  String? cancellationReason,  String? technicianPhone,  String createdAt)?  $default,) {final _that = this;
switch (_that) {
case _JobRequest() when $default != null:
return $default(_that.id,_that.clientId,_that.technicianProfileId,_that.techTeamId,_that.jobKind,_that.status,_that.timelineStep,_that.feeType,_that.feeAmount,_that.feePaid,_that.paymentMethod,_that.paymentDone,_that.mobilityIncluded,_that.agreedPrice,_that.agreedEta,_that.rating,_that.title,_that.address,_that.category,_that.district,_that.comment,_that.cancellationReason,_that.technicianPhone,_that.createdAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _JobRequest implements JobRequest {
  const _JobRequest({required this.id, this.clientId, this.technicianProfileId, this.techTeamId, required this.jobKind, required this.status, this.timelineStep = 0, this.feeType = '', this.feeAmount = 0, this.feePaid = false, this.paymentMethod, this.paymentDone = false, this.mobilityIncluded = false, this.agreedPrice, this.agreedEta, this.rating, this.title, this.address, this.category, this.district, this.comment, this.cancellationReason, this.technicianPhone, required this.createdAt});
  factory _JobRequest.fromJson(Map<String, dynamic> json) => _$JobRequestFromJson(json);

@override final  String id;
@override final  String? clientId;
@override final  int? technicianProfileId;
@override final  int? techTeamId;
@override final  String jobKind;
@override final  String status;
@override@JsonKey() final  int timelineStep;
@override@JsonKey() final  String feeType;
@override@JsonKey() final  int feeAmount;
@override@JsonKey() final  bool feePaid;
@override final  String? paymentMethod;
@override@JsonKey() final  bool paymentDone;
@override@JsonKey() final  bool mobilityIncluded;
@override final  int? agreedPrice;
/// When the technician expects to arrive, in their words (MVP-12).
@override final  String? agreedEta;
@override final  int? rating;
@override final  String? title;
@override final  String? address;
/// Trade slug (`CercaSeedData.categories`). `null` on jobs created
/// before trades were stored on their own.
@override final  String? category;
/// District slug (`CercaSeedData.districts`). Also present in the
/// restricted view technicians get for open auctions: it says roughly
/// where the job is, without the address.
@override final  String? district;
@override final  String? comment;
/// Why a cancelled job ended, in words for the client: their own note,
/// the technician withdrawing, or an expiry (MVP-09, MVP-11).
@override final  String? cancellationReason;
/// The assigned technician's mobile. Only sent to the job's client,
/// only while the job is active.
@override final  String? technicianPhone;
@override final  String createdAt;

/// Create a copy of JobRequest
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$JobRequestCopyWith<_JobRequest> get copyWith => __$JobRequestCopyWithImpl<_JobRequest>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$JobRequestToJson(this, );
}

@override
bool operator ==(Object other) {
  return identical(this, other) || (other.runtimeType == runtimeType&&other is _JobRequest&&(identical(other.id, id) || other.id == id)&&(identical(other.clientId, clientId) || other.clientId == clientId)&&(identical(other.technicianProfileId, technicianProfileId) || other.technicianProfileId == technicianProfileId)&&(identical(other.techTeamId, techTeamId) || other.techTeamId == techTeamId)&&(identical(other.jobKind, jobKind) || other.jobKind == jobKind)&&(identical(other.status, status) || other.status == status)&&(identical(other.timelineStep, timelineStep) || other.timelineStep == timelineStep)&&(identical(other.feeType, feeType) || other.feeType == feeType)&&(identical(other.feeAmount, feeAmount) || other.feeAmount == feeAmount)&&(identical(other.feePaid, feePaid) || other.feePaid == feePaid)&&(identical(other.paymentMethod, paymentMethod) || other.paymentMethod == paymentMethod)&&(identical(other.paymentDone, paymentDone) || other.paymentDone == paymentDone)&&(identical(other.mobilityIncluded, mobilityIncluded) || other.mobilityIncluded == mobilityIncluded)&&(identical(other.agreedPrice, agreedPrice) || other.agreedPrice == agreedPrice)&&(identical(other.agreedEta, agreedEta) || other.agreedEta == agreedEta)&&(identical(other.rating, rating) || other.rating == rating)&&(identical(other.title, title) || other.title == title)&&(identical(other.address, address) || other.address == address)&&(identical(other.category, category) || other.category == category)&&(identical(other.district, district) || other.district == district)&&(identical(other.comment, comment) || other.comment == comment)&&(identical(other.cancellationReason, cancellationReason) || other.cancellationReason == cancellationReason)&&(identical(other.technicianPhone, technicianPhone) || other.technicianPhone == technicianPhone)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode => Object.hashAll([runtimeType,id,clientId,technicianProfileId,techTeamId,jobKind,status,timelineStep,feeType,feeAmount,feePaid,paymentMethod,paymentDone,mobilityIncluded,agreedPrice,agreedEta,rating,title,address,category,district,comment,cancellationReason,technicianPhone,createdAt]);

@override
String toString() {
  return 'JobRequest(id: $id, clientId: $clientId, technicianProfileId: $technicianProfileId, techTeamId: $techTeamId, jobKind: $jobKind, status: $status, timelineStep: $timelineStep, feeType: $feeType, feeAmount: $feeAmount, feePaid: $feePaid, paymentMethod: $paymentMethod, paymentDone: $paymentDone, mobilityIncluded: $mobilityIncluded, agreedPrice: $agreedPrice, agreedEta: $agreedEta, rating: $rating, title: $title, address: $address, category: $category, district: $district, comment: $comment, cancellationReason: $cancellationReason, technicianPhone: $technicianPhone, createdAt: $createdAt)';
}


}

/// @nodoc
abstract mixin class _$JobRequestCopyWith<$Res> implements $JobRequestCopyWith<$Res> {
  factory _$JobRequestCopyWith(_JobRequest value, $Res Function(_JobRequest) _then) = __$JobRequestCopyWithImpl;
@override @useResult
$Res call({
 String id, String? clientId, int? technicianProfileId, int? techTeamId, String jobKind, String status, int timelineStep, String feeType, int feeAmount, bool feePaid, String? paymentMethod, bool paymentDone, bool mobilityIncluded, int? agreedPrice, String? agreedEta, int? rating, String? title, String? address, String? category, String? district, String? comment, String? cancellationReason, String? technicianPhone, String createdAt
});




}
/// @nodoc
class __$JobRequestCopyWithImpl<$Res>
    implements _$JobRequestCopyWith<$Res> {
  __$JobRequestCopyWithImpl(this._self, this._then);

  final _JobRequest _self;
  final $Res Function(_JobRequest) _then;

/// Create a copy of JobRequest
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? clientId = freezed,Object? technicianProfileId = freezed,Object? techTeamId = freezed,Object? jobKind = null,Object? status = null,Object? timelineStep = null,Object? feeType = null,Object? feeAmount = null,Object? feePaid = null,Object? paymentMethod = freezed,Object? paymentDone = null,Object? mobilityIncluded = null,Object? agreedPrice = freezed,Object? agreedEta = freezed,Object? rating = freezed,Object? title = freezed,Object? address = freezed,Object? category = freezed,Object? district = freezed,Object? comment = freezed,Object? cancellationReason = freezed,Object? technicianPhone = freezed,Object? createdAt = null,}) {
  return _then(_JobRequest(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as String,clientId: freezed == clientId ? _self.clientId : clientId // ignore: cast_nullable_to_non_nullable
as String?,technicianProfileId: freezed == technicianProfileId ? _self.technicianProfileId : technicianProfileId // ignore: cast_nullable_to_non_nullable
as int?,techTeamId: freezed == techTeamId ? _self.techTeamId : techTeamId // ignore: cast_nullable_to_non_nullable
as int?,jobKind: null == jobKind ? _self.jobKind : jobKind // ignore: cast_nullable_to_non_nullable
as String,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as String,timelineStep: null == timelineStep ? _self.timelineStep : timelineStep // ignore: cast_nullable_to_non_nullable
as int,feeType: null == feeType ? _self.feeType : feeType // ignore: cast_nullable_to_non_nullable
as String,feeAmount: null == feeAmount ? _self.feeAmount : feeAmount // ignore: cast_nullable_to_non_nullable
as int,feePaid: null == feePaid ? _self.feePaid : feePaid // ignore: cast_nullable_to_non_nullable
as bool,paymentMethod: freezed == paymentMethod ? _self.paymentMethod : paymentMethod // ignore: cast_nullable_to_non_nullable
as String?,paymentDone: null == paymentDone ? _self.paymentDone : paymentDone // ignore: cast_nullable_to_non_nullable
as bool,mobilityIncluded: null == mobilityIncluded ? _self.mobilityIncluded : mobilityIncluded // ignore: cast_nullable_to_non_nullable
as bool,agreedPrice: freezed == agreedPrice ? _self.agreedPrice : agreedPrice // ignore: cast_nullable_to_non_nullable
as int?,agreedEta: freezed == agreedEta ? _self.agreedEta : agreedEta // ignore: cast_nullable_to_non_nullable
as String?,rating: freezed == rating ? _self.rating : rating // ignore: cast_nullable_to_non_nullable
as int?,title: freezed == title ? _self.title : title // ignore: cast_nullable_to_non_nullable
as String?,address: freezed == address ? _self.address : address // ignore: cast_nullable_to_non_nullable
as String?,category: freezed == category ? _self.category : category // ignore: cast_nullable_to_non_nullable
as String?,district: freezed == district ? _self.district : district // ignore: cast_nullable_to_non_nullable
as String?,comment: freezed == comment ? _self.comment : comment // ignore: cast_nullable_to_non_nullable
as String?,cancellationReason: freezed == cancellationReason ? _self.cancellationReason : cancellationReason // ignore: cast_nullable_to_non_nullable
as String?,technicianPhone: freezed == technicianPhone ? _self.technicianPhone : technicianPhone // ignore: cast_nullable_to_non_nullable
as String?,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
