import { invoke } from "@tauri-apps/api/core";
import type { Comment } from "./bindings/Comment";
import type { RelPath } from "./bindings/RelPath";

export function commentsList(id: string): Promise<Comment[]> {
  return invoke("comments_list", { id });
}

export function commentsAdd(
  id: string,
  rel: RelPath,
  line: number,
  body: string,
  author?: string | null,
): Promise<Comment> {
  return invoke("comments_add", { id, rel, line, body, author: author ?? null });
}

export function commentsToggleResolved(id: string, commentId: string): Promise<void> {
  return invoke("comments_toggle_resolved", { id, commentId });
}

export function commentsDelete(id: string, commentId: string): Promise<void> {
  return invoke("comments_delete", { id, commentId });
}
