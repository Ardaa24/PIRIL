/**
 * Arama için metni sadeleştirir: büyük/küçük harf ve "ı" / "i" farkı gözetilmez. Türkçe
 * kuralla "Intel" küçük harfe "ıntel" diye döner; iki harfi birleştirmek hem "intel" hem
 * "ışık" aramasını çalıştırır.
 */
export function normalizeForSearch(text: string): string {
  return text.toLocaleLowerCase("tr-TR").replace(/ı/g, "i");
}

/** Metinlerden biri aranan ifadeyi içeriyor mu? Boş arama her şeye uyar. */
export function matchesSearch(query: string, texts: readonly (string | null)[]): boolean {
  const needle = normalizeForSearch(query.trim());
  return texts.some((text) => text !== null && normalizeForSearch(text).includes(needle));
}
