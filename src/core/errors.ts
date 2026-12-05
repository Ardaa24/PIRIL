/**
 * Rust komutlarının hataları arayüze düz metin olarak gelir (bkz. AppError).
 * Beklenmeyen bir şey gelirse verilen genel mesaj gösterilir.
 */
export function toErrorMessage(cause: unknown, fallback: string): string {
  return typeof cause === "string" && cause.length > 0 ? cause : fallback;
}
