import type { Paginated, FilteredPagination } from "../generated/pagination";
import type { Project } from "../generated/models";
import { toSearchParams } from "./helpers";
import { PUBLIC_API_URL } from "$env/static/public";

export async function getAllProjects(
  options: FilteredPagination,
): Promise<Paginated<Project>> {
  const query = toSearchParams(options);

  const resp = await fetch(`${PUBLIC_API_URL}/projects?${query}`, {
    method: "GET",
  });

  if (!resp.ok) throw new Error("oops");

  return (await resp.json()) as Paginated<Project>;
}
