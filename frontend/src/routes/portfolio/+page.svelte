<script lang="ts">
  import { onMount } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import Icon from "@iconify/svelte";
  import { getAllProjects } from "../../ts/api/projects";
  import { getAllTags } from "../../ts/api/tags";

  import type { Project, Tag } from "../../ts/generated/models";
  import type { Paginated } from "../../ts/generated/pagination";
  import ProjectCard from "../../components/ProjectCard.svelte";
  import SearchFilter from "../../components/SearchFilter.svelte";

  let options = $state({ limit: 4, offset: 0 });

  let tags = $state<Tag[]>([]);
  const selectedIds = new SvelteSet<number>();
  let search = $state("");
  let pages = $state<Paginated<Project> | null>(null);

  let current_page: number = $derived(
    pages ? Math.floor(pages.offset / pages.limit) + 1 : 0,
  );

  let visiblePages = $derived(
    pages ? getPageNumbers(current_page, pages.total_pages) : [],
  );

  onMount(async () => {
    await Promise.all([getProjects(), getTags()]);
  });

  async function getProjects() {
    pages = await getAllProjects({
      ...options,
      tags: selectedIds.size ? [...selectedIds].join(",") : undefined,
    });
  }

  async function getTags() {
    tags = await getAllTags();
  }

  async function movePage(new_offset: number) {
    options.offset = new_offset;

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
  <SearchFilter {tags} {selectedIds} bind:search onchange={() => movePage(0)} />
  {#if pages && pages.items.length > 0}
    <div class="grid">
      {#each pages?.items as project}
        <div class="s12 l6">
          <ProjectCard {project} open={false} />
        </div>
      {/each}
    </div>
  {:else}
    <div class="middle-align center-align vertical-padding">
      <div>
        <img
          class="medium-height"
          src="/images/runtly_not_found.webp"
          alt="Runtly (puppy)"
        />
        <h5>No projects found!</h5>
        <p>
          This page is as empty as Runtly's head. Try updating your selection.
        </p>
      </div>
    </div>
  {/if}
  {#if pages?.total_pages != undefined && pages?.total_pages > 0}
    <p class="info">
      Showing {current_page} of {pages?.total_pages}
      pages | {pages.total} total projects
    </p>
  {/if}
  <div class="row align-middle center-align">
    {#if pages && pages.total_pages > 0}
      <button
        class="fill square small"
        disabled={options.offset <= 1}
        onclick={() => movePage(options.offset - options.limit)}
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
            onclick={() => movePage((page - 1) * options.limit)}
          >
            {page}
          </button>
        {/if}
      {/each}

      <button
        class="fill square small"
        disabled={current_page == pages.total_pages}
        onclick={() => movePage(options.offset + options.limit)}
      >
        <Icon icon="material-symbols:keyboard-double-arrow-right" />
      </button>
    {/if}
  </div>
</div>
