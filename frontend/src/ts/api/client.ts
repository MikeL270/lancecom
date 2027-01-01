import { PUBLIC_API_URL } from "$env/static/public";
import type {
  ProjectDetail,
  ProjectStub,
  Tag,
  Institution,
} from "../generated/models";
import type { FilteredPagination, Paginated } from "../generated/pagination";
import { loadingState } from "../loading.svelte";

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message);
    this.name = "ApiError";
  }
}

export function toSearchParams(
  params: Record<string, string | number | undefined>,
): URLSearchParams {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== "") {
      search.set(key, String(value));
    }
  }
  return search;
}

export async function apiFetch<T>(
  path: string,
  params?: Record<string, string | number | undefined>,
): Promise<T> {
  const query = params ? toSearchParams(params).toString() : "";
  const url = `${PUBLIC_API_URL}${path}${query ? `?${query}` : ""}`;

  loadingState.start();
  try {
    const resp = await fetch(url);
    if (!resp.ok) {
      const body = await resp.json().catch(() => null);
      throw new ApiError(resp.status, body?.error ?? resp.statusText);
    }
    return (await resp.json()) as T;
  } finally {
    loadingState.stop();
  }
}

// Projects

export const fetchProjects = (params: FilteredPagination) =>
  apiFetch<Paginated<ProjectStub>>("/projects", params);

export const fetchProjectById = (id: number) =>
  apiFetch<ProjectDetail>(`/projects/${id}`);

// Tags

export const fetchTags = () => apiFetch<Tag[]>("/tags");

export const fetchTagById = (id: number) => apiFetch<Tag>(`/tags/${id}`);

// Institutions

export const fetchInstitutions = () => apiFetch<Institution[]>("/institutions");
