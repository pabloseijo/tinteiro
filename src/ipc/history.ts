import { invoke } from "@tauri-apps/api/core";
import type { FileDiff } from "./bindings/FileDiff";
import type { HistoryVersion } from "./bindings/HistoryVersion";
import type { RelPath } from "./bindings/RelPath";

export function historyList(id: string): Promise<HistoryVersion[]> {
  return invoke("history_list", { id });
}

export function historySnapshot(id: string, summary: string): Promise<HistoryVersion | null> {
  return invoke("history_snapshot", { id, summary });
}

export function historyDiff(id: string, versionId: string): Promise<FileDiff[]> {
  return invoke("history_diff", { id, versionId });
}

export function historyRestore(
  id: string,
  versionId: string,
  rel: RelPath,
  onlyMissing: boolean,
): Promise<void> {
  return invoke("history_restore", { id, versionId, rel, onlyMissing });
}

export function historyCompare(
  id: string,
  fromVersion: string,
  toVersion: string | null,
): Promise<FileDiff[]> {
  return invoke("history_compare", { id, fromVersion, toVersion });
}

export function historyCompilePdf(id: string, versionId: string): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("history_compile_pdf", { id, versionId });
}

export function historyExportZip(
  id: string,
  versionId: string,
  destination: string,
): Promise<void> {
  return invoke("history_export_zip", { id, versionId, destination });
}

export function historySetLabel(
  id: string,
  versionId: string,
  label: string,
  add: boolean,
): Promise<void> {
  return invoke("history_set_label", { id, versionId, label, add });
}

export function historyHasRestorePoint(id: string): Promise<boolean> {
  return invoke("history_has_restore_point", { id });
}

export function historyRestoreProject(
  id: string,
  versionId: string | null,
  protectedFiles: RelPath[],
): Promise<RelPath[]> {
  return invoke("history_restore_project", { id, versionId, protectedFiles });
}
