import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/api_exception.dart';
import '../../core/theme/app_colors.dart';
import '../cerca/presentation/widgets/cerca_text_styles.dart';
import '../job_request/application/job_session_controller.dart';

/// The reasons the backend accepts (`features/moderation/reports.rs`), in
/// the words the person reads.
const reportReasons = <(String, String)>[
  ('no_show', 'No se presentó o no respondió'),
  ('safety', 'Me sentí inseguro o hubo un riesgo'),
  ('harassment', 'Acoso, insultos o trato ofensivo'),
  ('fraud', 'Estafa, cobro indebido o pago por fuera'),
  ('quality', 'Trabajo mal hecho o daños'),
  ('other', 'Otro'),
];

/// "Reportar un problema" about the other person of a job (MVP-13).
/// [otherParty] is who is being reported, as the title reads it: "el
/// técnico", "el cliente".
Future<void> showReportProblemSheet(BuildContext context, {required String jobId, required String otherParty}) async {
  final sent = await showModalBottomSheet<bool>(
    context: context,
    isScrollControlled: true,
    useSafeArea: true,
    backgroundColor: Colors.white,
    shape: const RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(24))),
    builder: (_) => _ReportProblemSheet(jobId: jobId, otherParty: otherParty),
  );
  if (sent == true && context.mounted) {
    ScaffoldMessenger.of(context).showSnackBar(const SnackBar(
      content: Text('Recibimos tu reporte. Lo revisaremos y te escribiremos a tu correo.'),
    ));
  }
}

/// A plain button that opens the sheet, for the bottom of a job's screen.
class ReportProblemButton extends StatelessWidget {
  const ReportProblemButton({super.key, required this.jobId, required this.otherParty});

  final String jobId;
  final String otherParty;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: TextButton.icon(
        onPressed: () => showReportProblemSheet(context, jobId: jobId, otherParty: otherParty),
        style: TextButton.styleFrom(foregroundColor: AppColors.cercaTextSecondary, minimumSize: const Size(48, 48)),
        icon: const Icon(Icons.flag_outlined, size: 18),
        label: const Text('Reportar un problema'),
      ),
    );
  }
}

class _ReportProblemSheet extends ConsumerStatefulWidget {
  const _ReportProblemSheet({required this.jobId, required this.otherParty});

  final String jobId;
  final String otherParty;

  @override
  ConsumerState<_ReportProblemSheet> createState() => _ReportProblemSheetState();
}

class _ReportProblemSheetState extends ConsumerState<_ReportProblemSheet> {
  final _detail = TextEditingController();
  String? _reason;
  bool _sending = false;
  String? _error;

  @override
  void dispose() {
    _detail.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    final reason = _reason;
    if (reason == null) {
      setState(() => _error = 'Elige qué pasó.');
      return;
    }
    setState(() {
      _sending = true;
      _error = null;
    });
    try {
      await ref.read(jobRepositoryProvider).reportProblem(widget.jobId, reason: reason, detail: _detail.text.trim());
      if (mounted) Navigator.of(context).pop(true);
    } on ApiException catch (e) {
      if (mounted) setState(() => _error = e.message);
    } catch (_) {
      if (mounted) setState(() => _error = 'No pudimos enviar tu reporte. Inténtalo de nuevo.');
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: EdgeInsets.fromLTRB(20, 20, 20, 20 + MediaQuery.viewInsetsOf(context).bottom),
      child: SingleChildScrollView(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          mainAxisSize: MainAxisSize.min,
          children: [
            Text('Reportar un problema', style: CercaText.lora(fontSize: 20)),
            const SizedBox(height: 6),
            Text(
              'Cuéntanos qué pasó con ${widget.otherParty}. Una persona del equipo lo revisa; '
              '${widget.otherParty} no ve tu reporte.',
              style: CercaText.sora(fontSize: 13, color: AppColors.cercaTextSecondary, height: 1.4),
            ),
            const SizedBox(height: 14),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                for (final (slug, label) in reportReasons)
                  ChoiceChip(
                    label: Text(label),
                    selected: _reason == slug,
                    onSelected: _sending ? null : (_) => setState(() => _reason = slug),
                  ),
              ],
            ),
            // Cerca cannot help in the moment; the police can.
            if (_reason == 'safety') ...[
              const SizedBox(height: 12),
              Container(
                width: double.infinity,
                padding: const EdgeInsets.all(12),
                decoration: BoxDecoration(
                  color: AppColors.cercaDangerBg,
                  borderRadius: BorderRadius.circular(12),
                ),
                child: Text(
                  'Si estás en peligro ahora, llama al 105 (Policía Nacional).',
                  style: CercaText.sora(fontSize: 13, color: AppColors.cercaDangerText, fontWeight: FontWeight.w600),
                ),
              ),
            ],
            const SizedBox(height: 14),
            TextField(
              controller: _detail,
              enabled: !_sending,
              maxLength: 1000,
              maxLines: 4,
              minLines: 3,
              textCapitalization: TextCapitalization.sentences,
              decoration: const InputDecoration(labelText: 'Detalle (opcional)'),
            ),
            if (_error != null) ...[
              const SizedBox(height: 4),
              Text(_error!, style: CercaText.sora(fontSize: 13, color: AppColors.cercaDangerText)),
            ],
            const SizedBox(height: 12),
            SizedBox(
              width: double.infinity,
              child: FilledButton(
                onPressed: _sending ? null : _send,
                style: FilledButton.styleFrom(backgroundColor: AppColors.cercaPrimary, minimumSize: const Size(48, 48)),
                child: Text(_sending ? 'Enviando…' : 'Enviar reporte'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
