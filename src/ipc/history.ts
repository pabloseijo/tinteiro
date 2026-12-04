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

export function historyRestore(id: string, versionId: string, rel: RelPath): Promise<void> {
  return invoke("history_restore", { id, versionId, rel });
}
