import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../../../core/network/api_exception.dart';
import '../../../../core/router/route_paths.dart';
import '../../../../core/router/back_navigation.dart';
import '../../../../core/theme/app_colors.dart';
import '../../../cerca/application/cerca_seed_data.dart';
import '../../../credits/application/credits_controller.dart';
import '../../../cerca/presentation/widgets/cerca_header.dart';
import '../../../cerca/presentation/widgets/cerca_text_styles.dart';
import '../../../cerca/presentation/widgets/primary_action_button.dart';
import '../../../job_request/application/active_job_controller.dart';
import '../../../job_request/application/job_session_controller.dart';
import '../../../job_request/application/technician_jobs_controller.dart';
import '../../../job_request/domain/job_request.dart';
import '../../../moderation/report_problem_sheet.dart';
import '../../../tracking/application/tracking_controller.dart';
import '../../application/tech_profile_controller.dart';

class TechnicianJobDetailScreen extends ConsumerStatefulWidget {
  const TechnicianJobDetailScreen({super.key});

  @override
  ConsumerState<TechnicianJobDetailScreen> createState() => _TechnicianJobDetailScreenState();
}

class _TechnicianJobDetailScreenState extends ConsumerState<TechnicianJobDetailScreen> {
  final _priceController = TextEditingController();
  final _etaController = TextEditingController();
  bool _submitting = false;
  bool _advancing = false;

  @override
  void dispose() {
    _priceController.dispose();
    _etaController.dispose();
    super.dispose();
  }

  Future<void> _submitOffer(String jobId) async {
    final price = int.tryParse(_priceController.text.trim());
    final eta = _etaController.text.trim();
    if (price == null || price <= 0 || eta.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Ingresa un precio válido y un tiempo estimado.')));
      return;
    }
    if (_submitting) return;
    setState(() => _submitting = true);
    try {
      await ref.read(technicianJobsControllerProvider.notifier).submitOffer(jobId, price: price, eta: eta);
      // The new offer holds one credit back.
      ref.invalidate(creditsOverviewProvider);
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Oferta enviada.')));
      context.go(RoutePaths.technicianJobs);
    } catch (e) {
      if (!mounted) return;
      final message = e is ApiException ? e.message : 'No se pudo enviar la oferta.';
      // 402: no free credit to back the offer — offer the way out.
      final outOfCredits = e is ApiException && e.statusCode == 402;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(
        content: Text(message),
        action: outOfCredits
            ? SnackBarAction(label: 'Comprar', onPressed: () => context.push(RoutePaths.techCredits))
            : null,
      ));
    } finally {
      if (mounted) setState(() => _submitting = false);
    }
  }

  Future<void> _respondDirect({required bool accept}) async {
    final jobId = ref.read(jobSessionControllerProvider);
    if (jobId == null || _advancing) return;
    // Accepting commits to a price and a time, like an offer (MVP-12).
    final price = int.tryParse(_priceController.text.trim());
    final eta = _etaController.text.trim();
    if (accept && (price == null || price <= 0 || eta.isEmpty)) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Indica tu precio y cuándo puedes ir antes de aceptar.')),
      );
      return;
    }
    setState(() => _advancing = true);
    try {
      final repo = ref.read(jobRepositoryProvider);
      if (accept) {
        await repo.acceptDirect(jobId, price: price!, eta: eta);
      } else {
        await repo.declineDirect(jobId);
      }
      ref.invalidate(activeJobControllerProvider);
      ref.invalidate(creditsOverviewProvider);
      ref.invalidate(technicianJobsControllerProvider);
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(
        content: Text(accept ? 'Trabajo aceptado. Se descontó 1 crédito.' : 'Solicitud rechazada.'),
      ));
      if (!accept) context.go(RoutePaths.technicianJobs);
    } catch (e) {
      if (!mounted) return;
      final message = e is ApiException ? e.message : 'No se pudo responder la solicitud.';
      final outOfCredits = e is ApiException && e.statusCode == 402;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(
        content: Text(message),
        action: outOfCredits
            ? SnackBarAction(label: 'Comprar', onPressed: () => context.push(RoutePaths.techCredits))
            : null,
      ));
    } finally {
      if (mounted) setState(() => _advancing = false);
    }
  }

  /// Leaving a job already accepted (MVP-09). Says what it costs before
  /// asking for the reason the client will read.
  Future<void> _withdraw(String jobId, {required bool isAuction}) async {
    final reason = await showDialog<String>(context: context, builder: (_) => _WithdrawDialog(isAuction: isAuction));
    if (reason == null || !mounted) return;
    setState(() => _advancing = true);
    try {
      final reopened = await ref.read(jobRepositoryProvider).withdraw(jobId, reason: reason);
      ref.invalidate(activeJobControllerProvider);
      ref.invalidate(technicianJobsControllerProvider);
      if (!mounted) return;
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(
        content: Text(reopened
            ? 'Te retiraste. El cliente podrá elegir otra oferta.'
            : 'Te retiraste. Avisamos al cliente.'),
      ));
      context.go(RoutePaths.technicianJobs);
    } catch (e) {
      if (!mounted) return;
      final message = e is ApiException ? e.message : 'No se pudo completar el retiro.';
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message)));
    } finally {
      if (mounted) setState(() => _advancing = false);
    }
  }

  Future<void> _advance() async {
    if (_advancing) return;
    setState(() => _advancing = true);
    try {
      await ref.read(activeJobControllerProvider.notifier).advance();
      final result = ref.read(activeJobControllerProvider);
      if (result.hasError) throw result.error!;
    } catch (e) {
      if (!mounted) return;
      final message = e is ApiException ? e.message : 'No se pudo actualizar el estado.';
      ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message)));
    } finally {
      if (mounted) setState(() => _advancing = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final jobId = ref.watch(jobSessionControllerProvider);
    final jobAsync = ref.watch(activeJobControllerProvider);
    final job = jobAsync.value;
    final myProfile = ref.watch(techProfileControllerProvider).value;
    final sharingStatus = ref.watch(locationSharingControllerProvider);

    ref.listen(locationSharingControllerProvider, (previous, next) {
      final message = switch (next) {
        LocationSharingStatus.permissionDenied => 'Necesitamos permiso de ubicación para compartirla.',
        LocationSharingStatus.serviceDisabled => 'Activa el GPS del dispositivo para compartir tu ubicación.',
        LocationSharingStatus.error => 'No se pudo actualizar tu ubicación.',
        _ => null,
      };
      if (message != null) {
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text(message)));
      }
    });

    if (jobId == null || (jobAsync.isLoading && job == null)) {
      return const Scaffold(body: Center(child: CircularProgressIndicator()));
    }
    if (job == null) {
      return Scaffold(
        body: SafeArea(
          child: Column(
            children: [
              CercaHeader(title: 'Detalle del trabajo', onBack: () => context.goBack(RoutePaths.technicianJobs)),
              Expanded(
                child: Center(
                  child: Text('No se pudo cargar este trabajo.', style: CercaText.sora(fontSize: 14)),
                ),
              ),
            ],
          ),
        ),
      );
    }

    final isAssignedToMe = myProfile != null && job.technicianProfileId == myProfile.id;
    final isOpenForBid = job.jobKind == 'bidding' && job.technicianProfileId == null;
    // A direct hire waits for this technician's answer before it starts.
    final awaitsMyAnswer = isAssignedToMe && job.jobKind == 'direct' && job.isPending;

    // The bottom button is taken by "Avanzar estado" while the job is under
    // way, which is exactly when the client most needs to be reachable —
    // so the chat also lives in the header for the assigned technician.
    final showHeaderChat = isAssignedToMe && !job.isCancelled;

    return Scaffold(
      backgroundColor: Colors.white,
      body: SafeArea(
        child: Column(
          children: [
            CercaHeader(
              title: 'Detalle del trabajo',
              onBack: () => context.goBack(RoutePaths.technicianJobs),
              trailing: showHeaderChat
                  ? IconButton(
                      tooltip: 'Chatear con el cliente',
                      onPressed: () => context.push(RoutePaths.chatFor(job.id)),
                      style: IconButton.styleFrom(backgroundColor: AppColors.cercaSurfaceTint),
                      icon: const Icon(Icons.chat_bubble_outline_rounded, color: AppColors.cercaPrimary, size: 20),
                    )
                  : null,
            ),
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(20, 4, 20, 20),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    if (job.title?.isNotEmpty == true) ...[
                      Text(job.title!, style: CercaText.lora(fontSize: 18)),
                      const SizedBox(height: 4),
                    ],
                    if (job.address?.isNotEmpty == true) ...[
                      Text(job.address!, style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary)),
                      const SizedBox(height: 12),
                    ],
                    Container(
                      width: double.infinity,
                      padding: const EdgeInsets.all(14),
                      decoration: BoxDecoration(
                        color: Colors.white,
                        border: Border.all(color: AppColors.cercaBorder),
                        borderRadius: BorderRadius.circular(14),
                      ),
                      child: Column(
                        children: [
                          _Row('Estado', job.statusLabel),
                          const SizedBox(height: 6),
                          _Row('Tipo', job.kindLabel),
                          if (isAssignedToMe && !job.isPending) ...[
                            const SizedBox(height: 6),
                            _Row('Progreso', CercaSeedData.timelineSteps.firstWhere((s) => s.step == job.timelineStep, orElse: () => CercaSeedData.timelineSteps.first).label),
                          ],
                          if (isAssignedToMe && job.agreedPrice != null) ...[
                            const SizedBox(height: 6),
                            _Row('Precio acordado', 'S/ ${job.agreedPrice}'),
                          ],
                          if (isAssignedToMe && (job.agreedEta?.isNotEmpty ?? false)) ...[
                            const SizedBox(height: 6),
                            _Row('Llegada', job.agreedEta!),
                          ],
                        ],
                      ),
                    ),
                    const SizedBox(height: 20),
                    if (isOpenForBid) ...[
                      Text('Enviar oferta', style: CercaText.sora(fontSize: 13.5, fontWeight: FontWeight.w600)),
                      const SizedBox(height: 4),
                      const _CreditsHint(),
                      const SizedBox(height: 10),
                      TextField(
                        controller: _priceController,
                        keyboardType: TextInputType.number,
                        decoration: const InputDecoration(labelText: 'Precio en soles', hintText: 'Ej.: 120'),
                      ),
                      const SizedBox(height: 10),
                      TextField(
                        controller: _etaController,
                        decoration: const InputDecoration(labelText: 'Cuándo puedes ir', hintText: 'Ej.: Hoy, 16:00'),
                      ),
                    ] else if (awaitsMyAnswer) ...[
                      Text('Un cliente te pidió este trabajo directamente.', style: CercaText.sora(fontSize: 13.5, fontWeight: FontWeight.w600)),
                      const SizedBox(height: 4),
                      Text(
                        'Si lo aceptas se descuenta 1 crédito y el cliente verá tu precio y cuándo llegas. Rechazarlo es gratis.',
                        style: CercaText.sora(fontSize: 12.5, color: AppColors.cercaTextSecondary, height: 1.4),
                      ),
                      const SizedBox(height: 12),
                      TextField(
                        controller: _priceController,
                        keyboardType: TextInputType.number,
                        decoration: const InputDecoration(labelText: 'Tu precio en soles', hintText: 'Ej.: 120'),
                      ),
                      const SizedBox(height: 10),
                      TextField(
                        controller: _etaController,
                        decoration: const InputDecoration(labelText: 'Cuándo puedes ir', hintText: 'Ej.: Hoy, 16:00'),
                      ),
                      const SizedBox(height: 12),
                      SizedBox(
                        width: double.infinity,
                        child: OutlinedButton(
                          onPressed: _advancing ? null : () => _respondDirect(accept: false),
                          style: OutlinedButton.styleFrom(minimumSize: const Size(0, 48)),
                          child: const Text('Rechazar solicitud'),
                        ),
                      ),
                    ] else if (isAssignedToMe) ...[
                      Text('Este trabajo está asignado a ti.', style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary)),
                      if (job.isActive) ...[
                        const SizedBox(height: 16),
                        Container(
                          padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
                          decoration: BoxDecoration(
                            color: Colors.white,
                            border: Border.all(color: AppColors.cercaBorder),
                            borderRadius: BorderRadius.circular(14),
                          ),
                          child: Row(
                            children: [
                              Expanded(
                                child: Column(
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    Text('Compartir mi ubicación', style: CercaText.sora(fontSize: 13, fontWeight: FontWeight.w600)),
                                    Text(
                                      sharingStatus == LocationSharingStatus.sharing ? 'El cliente puede ver dónde vas.' : 'Actívalo cuando salgas hacia el trabajo.',
                                      style: CercaText.sora(fontSize: 11.5, color: AppColors.cercaTextSecondary),
                                    ),
                                  ],
                                ),
                              ),
                              Switch(
                                value: sharingStatus == LocationSharingStatus.sharing,
                                activeThumbColor: AppColors.cercaPrimary,
                                onChanged: (value) {
                                  final notifier = ref.read(locationSharingControllerProvider.notifier);
                                  if (value) {
                                    notifier.start(jobId);
                                  } else {
                                    notifier.stop();
                                  }
                                },
                              ),
                            ],
                          ),
                        ),
                        const SizedBox(height: 12),
                        Center(
                          child: TextButton.icon(
                            onPressed: _advancing ? null : () => _withdraw(job.id, isAuction: job.jobKind == 'bidding'),
                            style: TextButton.styleFrom(foregroundColor: AppColors.cercaDangerText),
                            icon: const Icon(Icons.logout_rounded, size: 18),
                            label: const Text('No puedo hacer este trabajo'),
                          ),
                        ),
                      ],
                      const SizedBox(height: 4),
                      ReportProblemButton(jobId: job.id, otherParty: 'el cliente'),
                    ],
                  ],
                ),
              ),
            ),
            if (awaitsMyAnswer)
              PrimaryActionButton(
                label: _advancing ? 'Enviando…' : 'Aceptar trabajo · 1 crédito',
                enabled: !_advancing,
                onTap: () => _respondDirect(accept: true),
              )
            else if (isOpenForBid)
              PrimaryActionButton(
                label: _submitting ? 'Enviando…' : 'Enviar oferta',
                enabled: !_submitting,
                onTap: () => _submitOffer(jobId),
              )
            else if (isAssignedToMe && job.isActive && job.timelineStep < 3)
              PrimaryActionButton(
                label: _advancing ? 'Actualizando…' : 'Avanzar estado',
                enabled: !_advancing,
                onTap: _advance,
              )
            else if (isAssignedToMe)
              PrimaryActionButton(label: 'Chatear', onTap: () => context.push(RoutePaths.chatFor(job.id))),
          ],
        ),
      ),
    );
  }
}

class _Row extends StatelessWidget {
  const _Row(this.label, this.value);
  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Text(label, style: CercaText.sora(fontSize: 12.5, color: AppColors.cercaTextSecondary)),
        Text(value, style: CercaText.sora(fontSize: 12.5, fontWeight: FontWeight.w600)),
      ],
    );
  }
}

/// "Si te eligen, se descuenta 1 crédito" next to the offer form, with the
/// free credits left and a way to buy more.
class _CreditsHint extends ConsumerWidget {
  const _CreditsHint();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final available = ref.watch(creditsOverviewProvider).value?.wallet.available;
    final empty = available == 0;
    return Row(
      children: [
        Expanded(
          child: Text(
            available == null
                ? 'Si el cliente elige tu oferta, se descuenta 1 crédito.'
                : empty
                    ? 'No tienes créditos libres para ofertar.'
                    : 'Si el cliente te elige, se descuenta 1 crédito. Tienes $available disponible${available == 1 ? '' : 's'}.',
            style: CercaText.sora(
              fontSize: 12,
              color: empty ? AppColors.cercaWarnText : AppColors.cercaTextSecondary,
              height: 1.4,
            ),
          ),
        ),
        TextButton(
          onPressed: () => context.push(RoutePaths.techCredits),
          style: TextButton.styleFrom(minimumSize: const Size(48, 48)),
          child: Text(empty ? 'Comprar' : 'Ver'),
        ),
      ],
    );
  }
}

/// Asks why, after saying what withdrawing costs. Returns the reason, or
/// `null` if the technician changed their mind.
class _WithdrawDialog extends StatefulWidget {
  const _WithdrawDialog({required this.isAuction});

  final bool isAuction;

  @override
  State<_WithdrawDialog> createState() => _WithdrawDialogState();
}

class _WithdrawDialogState extends State<_WithdrawDialog> {
  final _reason = TextEditingController();
  String? _error;

  @override
  void dispose() {
    _reason.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('¿Retirarte de este trabajo?'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            [
              'No se devuelve el crédito y quedará registrado en tu perfil.',
              widget.isAuction
                  ? 'El cliente podrá elegir otra oferta y no podrás volver a ofertar.'
                  : 'La solicitud se cancelará.',
            ].join(' '),
            style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary, height: 1.4),
          ),
          const SizedBox(height: 12),
          TextField(
            controller: _reason,
            maxLength: 300,
            maxLines: 3,
            minLines: 2,
            textCapitalization: TextCapitalization.sentences,
            decoration: InputDecoration(
              labelText: 'Motivo (lo verá el cliente)',
              errorText: _error,
            ),
          ),
        ],
      ),
      actions: [
        TextButton(onPressed: () => Navigator.of(context).pop(), child: const Text('Volver')),
        TextButton(
          style: TextButton.styleFrom(foregroundColor: AppColors.cercaDangerText),
          onPressed: () {
            final reason = _reason.text.trim();
            if (reason.isEmpty) {
              setState(() => _error = 'Cuéntale al cliente por qué.');
              return;
            }
            Navigator.of(context).pop(reason);
          },
          child: const Text('Retirarme'),
        ),
      ],
    );
  }
}
