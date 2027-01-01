import { invoke } from "@tauri-apps/api/core";
import type {
  ServiceChange,
  ServiceChangePlan,
  ServiceChangeResult,
  ServiceInfo,
} from "./types";

/** Bu bilgisayardaki Windows servisleri. Sadece okur; yönetici izni gerekmez. */
export function fetchServices(): Promise<ServiceInfo[]> {
  return invoke<ServiceInfo[]>("list_services");
}

/** Kuru çalıştırma: hiçbir şeyi değiştirmez, onaylanırsa neyin değişeceğini döndürür. */
export function previewServiceChanges(names: string[]): Promise<ServiceChangePlan> {
  return invoke<ServiceChangePlan>("preview_service_changes", { names });
}

/**
 * Başlangıç türlerini tek bir yönetici onayıyla değiştirir. Rust her birini önce değişiklik
 * kaydına yazar; çalışan servis durdurulmaz.
 */
export function applyServiceChanges(changes: ServiceChange[]): Promise<ServiceChangeResult[]> {
  return invoke<ServiceChangeResult[]>("apply_service_changes", { changes });
}
