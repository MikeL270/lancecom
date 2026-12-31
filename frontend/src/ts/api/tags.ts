import type { Tag } from "../generated/models";
import { PUBLIC_API_URL } from "$env/static/public";

export async function getAllTags(): Promise<Tag[]> {
  const resp = await fetch(`${PUBLIC_API_URL}/tags`, {
    method: "GET",
  });

  if (!resp.ok) throw new Error("oops");

  return (await resp.json()) as Tag[];
}
