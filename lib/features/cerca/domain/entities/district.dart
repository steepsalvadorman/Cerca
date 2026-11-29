/// A district Cerca operates in (Lima Metropolitana and Callao).
///
/// [id] is the slug the backend stores and matches on
/// (`DISTRICTS` in `backend/src/shared/catalog.rs`); [label] is what
/// people read.
class District {
  const District({required this.id, required this.label});

  final String id;
  final String label;
}
