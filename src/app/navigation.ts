import { ref } from "vue";
import { DEFAULT_SECTION_ID } from "./sections";

/** Ekranda açık olan bölüm. */
export const activeSectionId = ref(DEFAULT_SECTION_ID);

/** Bir ekrandan başka bir bölüme geçmek için. */
export function goToSection(id: string): void {
  activeSectionId.value = id;
}
