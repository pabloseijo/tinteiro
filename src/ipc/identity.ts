import { invoke } from "@tauri-apps/api/core";
import type { IdentityLookup } from "./bindings/IdentityLookup";
import type { InstitutionPolicy } from "./bindings/InstitutionPolicy";
import type { ProjectIdentity } from "./bindings/ProjectIdentity";

export function projectIdentityGet(key: string): Promise<IdentityLookup> {
  return invoke("project_identity_get", { key });
}

export function projectIdentitySet(key: string, displayName: string): Promise<ProjectIdentity> {
  return invoke("project_identity_set", { key, displayName });
}

export function projectIdentityClear(key?: string): Promise<void> {
  return invoke("project_identity_clear", { key: key ?? null });
}

export function policyGet(): Promise<InstitutionPolicy | null> {
  return invoke("policy_get");
}
