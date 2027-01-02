/** SegmentedControl için tek bir seçenek. */
export interface SegmentOption<V extends string> {
  value: V;
  label: string;
}

/** `ResultPanel` içindeki bir satır. */
export interface ResultItem {
  key: string;
  name: string;
  tone: "success" | "info" | "error";
  /** Ne olduğu, kısa metinle. */
  outcome: string;
  message: string | null;
}
