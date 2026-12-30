<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { getAllProjects } from "../../ts/api/projects";
  import ProjectCard from "../../components/ProjectCard.svelte";
  import type { Project } from "../../ts/generated/Project";
  import type { Paginated } from "../../ts/generated/Paginated";

  let per_page: number = $state(1);
  let offset: number = $state(0);
  let pages = $state<Paginated<Project> | null>(null);

  let current_page: number = $derived(
    pages ? Math.floor(pages.offset / pages.limit) + 1 : 0,
  );

  let visiblePages = $derived(
    pages ? getPageNumbers(current_page, pages.total_pages) : [],
  );

  onMount(async () => {
    await getProjects();
  });

  async function getProjects() {
    pages = await getAllProjects(per_page, offset);
  }

  async function movePage(new_offset: number) {
    offset = new_offset;

    await getProjects();
  }

  function getPageNumbers(current: number, total: number): (number | "...")[] {
    if (total <= 7) {
      return Array.from({ length: total }, (_, i) => i + 1);
    }

    const keep = new Set<number>([1, total, current - 1, current, current + 1]);
    if (current <= 3) [2, 3, 4].forEach((n) => keep.add(n));
    if (current >= total - 2)
      [total - 3, total - 2, total - 1].forEach((n) => keep.add(n));

    const sorted = [...keep]
      .filter((n) => n >= 1 && n <= total)
      .sort((a, b) => a - b);

    const result: (number | "...")[] = [];
    for (let i = 0; i < sorted.length; i++) {
      const prev = sorted[i - 1];
      const curr = sorted[i];
      if (prev !== undefined) {
        if (curr - prev === 2)
          result.push(prev + 1); // never show "..." for a single number gap
        else if (curr - prev > 2) result.push("...");
      }
      result.push(curr);
    }
    return result;
  }
</script>

<div>
  <nav class="no-space">
    <div class="max field border prefix left-round">
      <Icon icon="material-symbols:search" />
      <input type="text" id="search" />
    </div>
    <button class="large right-round">Search</button>
  </nav>
  <div class="grid">
    {#each pages?.items as project}
      <div class="s12 l6">
        <ProjectCard {project} open={false} />
      </div>
    {/each}
  </div>
  {#if pages?.total_pages != undefined}
    <p class="info">
      Showing {current_page} of {pages?.total_pages}
      pages | {pages.total} total projects
    </p>
  {/if}
  <div class="row align-middle center-align">
    {#if pages?.total_pages != undefined}
      <button
        class="fill square small"
        disabled={offset <= 1}
        onclick={() => movePage(offset - per_page)}
      >
        <Icon icon="material-symbols:keyboard-double-arrow-left" />
      </button>

      {#each visiblePages as page}
        {#if page === "..."}
          <span class="small-padding">…</span>
        {:else}
          <button
            class="square small border"
            class:primary={page === current_page}
            class:fill={page === current_page}
            onclick={() => movePage((page - 1) * per_page)}
          >
            {page}
          </button>
        {/if}
      {/each}

      <button
        class="fill square small"
        disabled={current_page == pages.total_pages}
        onclick={() => movePage(offset + per_page)}
      >
        <Icon icon="material-symbols:keyboard-double-arrow-right" />
      </button>
    {/if}
  </div>
</div>
