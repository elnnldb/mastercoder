/// Lab 10-02 — feature modules
///
/// **WHY:** Domain importing UI/data creates cycles and “god packages”.
/// Allowed edges: ui→domain, data→domain. Never domain→ui/data or ui→data.
///
/// **WORKED EXAMPLE:** ui→domain true; domain→ui false; ui→data false.
///
/// **HARD MODE:** Blank allowedImport; encode the DAG blind.
bool allowedImport({required String fromLayer, required String toLayer}) {
  if (fromLayer == 'ui' && toLayer == 'domain') return true;
  if (fromLayer == 'data' && toLayer == 'domain') return true;
  return false;
}
