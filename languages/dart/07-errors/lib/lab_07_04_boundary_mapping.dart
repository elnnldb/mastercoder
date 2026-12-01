/// Lab 07-04 — Boundary mapping
///
/// **WHY:** Domain codes must not leak HTTP status into the core. Map at the
/// edge only — controllers/gateways translate `not_found`→404, `conflict`→409,
/// unknown→500. Keeps domain free of transport and makes alternate adapters
/// (gRPC, CLI) possible without rewriting rules.
///
/// **WORKED EXAMPLE:** `not_found`→404, `conflict`→409, `weird`→500; body = code.
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

class DomainError implements Exception {
  final String code;
  DomainError(this.code);
}

class ApiError {
  final int status;
  final String body;
  ApiError(this.status, this.body);
}

/// Map domain → API at the boundary.
/// not_found→404, conflict→409, else 500. body = code.
ApiError toApi(DomainError e) {
  final status = switch (e.code) {
    'not_found' => 404,
    'conflict' => 409,
    // Unknown domain codes become opaque 500s — do not invent statuses in core.
    _ => 500,
  };
  return ApiError(status, e.code);
}
