import type { Paginated } from "../../ts/generated/Paginated";
import type { Project } from "../generated/Project";
import { PUBLIC_API_URL } from "$env/static/public";

export async function getAllProjects(
  limit: number,
  offset: number,
): Promise<Paginated<Project>> {
  const resp = await fetch(
    `${PUBLIC_API_URL}/projects?limit=${limit}&offset=${offset}`,
    {
      method: "GET",
    },
  );

  if (!resp.ok) throw new Error("oops");

  return await resp.json();
}
