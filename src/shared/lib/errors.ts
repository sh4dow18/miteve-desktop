//! User-facing error messages: technical Rust errors become short Spanish
//! texts suitable for banners and toasts.

const PREFIXES = [
  "authentication error: ",
  "network error: ",
  "configuration error: ",
  "not found: ",
  "conflict: ",
  "service unavailable: ",
  "io error: ",
];

export function friendlyError(error: unknown): string {
  const raw =
    error instanceof Error
      ? error.message
      : typeof error === "string"
        ? error
        : JSON.stringify(error);

  const lower = raw.toLowerCase();
  if (
    lower.includes("401") ||
    lower.includes("unauthorized") ||
    lower.includes("bad credentials") ||
    lower.includes("invalid credentials")
  ) {
    return "Correo o contraseña incorrectos.";
  }
  if (raw.includes("API base URL is not configured")) {
    return "Configura la URL de la API en Ajustes.";
  }
  if (lower.includes("keychain")) {
    return "No se pudo acceder al almacén seguro del sistema.";
  }
  if (lower.includes("os error 11001") || lower.includes("dns") || lower.includes("connect")) {
    return "No hay conexión con la API. Revisa la URL y tu red.";
  }

  const stripped = PREFIXES.reduce(
    (text, prefix) => (text.startsWith(prefix) ? text.slice(prefix.length) : text),
    raw,
  );
  return stripped || "Ocurrió un error inesperado.";
}
