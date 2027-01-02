<script lang="ts">
  import { onMount } from "svelte";
  import { loadingState } from "../../ts/loading.svelte";
  import { SvelteSet } from "svelte/reactivity";
  import Icon from "@iconify/svelte";

  import type {
    Institution,
    ProjectStub,
    ProjectDetail,
    Tag,
  } from "../../ts/generated/models";
  import type { Paginated } from "../../ts/generated/pagination";
  import ProjectCard from "../../components/ProjectCard.svelte";
  import ProjectPage from "../../components/ProjectPage.svelte";
  import SearchFilter from "../../components/SearchFilter.svelte";
  import {
    fetchProjects,
    fetchProjectById,
    fetchTags,
    fetchInstitutions,
    ApiError,
  } from "../../ts/api/client";

  let options = $state({ limit: 6, offset: 0 });
  let error = $state<string | null>(null);

  let tags = $state<Tag[]>([]);
  let institutions = $state<Institution[]>([]);

  const selectedTagIds = new SvelteSet<number>();
  const selectedInstitutionIds = new SvelteSet<number>();

  let search = $state("");

  let pages = $state<Paginated<ProjectStub> | null>(null);
  let project: ProjectDetail | null = $state(null);
  let pageOpen = $state(false);

  let current_page: number = $derived(
    pages ? Math.floor(pages.offset / pages.limit) + 1 : 0,
  );

  let visiblePages = $derived(
    pages ? getPageNumbers(current_page, pages.total_pages) : [],
  );

  onMount(async () => {
    for (const src of [
      "/images/romeo_loading.webp",
      "/images/runtly_not_found.webp",
    ]) {
      const img = new Image();
      img.src = src;
      img.decode().catch(() => {});
    }

    await Promise.all([getProjects(), getTags(), getInstitutions()]);
  });

  async function getProjects() {
    error = null;
    try {
      pages = await fetchProjects({
        ...options,
        tags: selectedTagIds.size ? [...selectedTagIds].join(",") : undefined,
        institutions: selectedInstitutionIds.size
          ? [...selectedInstitutionIds].join(",")
          : undefined,
        q: search,
      });
    } catch (e) {
      error =
        e instanceof ApiError
          ? `Error ${e.status}: ${e.message}`
          : "Unable to reach the server.";
    }
  }

  async function openProject(id: number) {
    error = null;
    try {
      project = await fetchProjectById(id);
    } catch (e) {
      error =
        e instanceof ApiError
          ? `Error ${e.status}: ${e.message}`
          : "Unable to reach the server.";
    }

    pageOpen = true;
  }

  async function getTags() {
    error = null;
    try {
      tags = await fetchTags();
    } catch (e) {
      error =
        e instanceof ApiError
          ? `Error ${e.status}: ${e.message}`
          : "Unable to reach the server.";
    }
  }

  async function getInstitutions() {
    error = null;
    try {
      institutions = await fetchInstitutions();
    } catch (e) {
      error =
        e instanceof ApiError
          ? `Error ${e.status}: ${e.message}`
          : "Unable to reach the server.";
    }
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

<div class="portfolio-page">
  <SearchFilter
    {tags}
    {institutions}
    {selectedTagIds}
    {selectedInstitutionIds}
    bind:search
    onchange={() => movePage(0)}
    onsearch={() => movePage(0)}
  />
  {#if error}
    <div class="middle-align center-align state-center vertical">
      <div class="row center-align">
        <Icon icon="fluent:cloud-error-48-regular" width="8em" height="8em"
        ></Icon>
        <h2>{error}</h2>
      </div>
      <button
        class="large-elevate extra"
        onclick={async () => await Promise.all([getProjects(), getTags()])}
      >
        <Icon icon="carbon:retry-failed" />
        Retry</button
      >
    </div>
  {:else if !loadingState.visible && (!pages || pages.items.length > 0)}
    {#if pages && pages.items.length > 0}
      <div class="state-center">
        <div class="grid max">
          {#each pages?.items as project}
            <div class="s12 l6">
              <ProjectCard {project} onopen={() => openProject(project.id)} />
            </div>
          {/each}
        </div>
      </div>
    {:else}
      <div class="state-center"></div>
    {/if}
  {/if}
  <div
    class="middle-align center-align state-center"
    style:display={!error &&
    !loadingState.visible &&
    pages &&
    pages.items.length === 0
      ? undefined
      : "none"}
  >
    <div>
      <img
        decoding="sync"
        class="small-height"
        src="/images/runtly_not_found.webp"
        alt="Runtly (puppy)"
      />
      <h5>No projects found!</h5>
      <p>
        This page is as empty as Runtly's head. Try updating your selection.
      </p>
    </div>
  </div>
  <div
    class="middle-align center-align state-center"
    style:display={loadingState.visible ? undefined : "none"}
  >
    <div
      class="shape loading-indicator secondary small-width small-height rotate"
    >
      <img
        decoding="sync"
        class="responsive"
        src="/images/romeo_loading.webp"
        alt="Romeo (puppy)"
      />
    </div>
  </div>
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

<ProjectPage project={project as ProjectDetail} bind:open={pageOpen}
></ProjectPage>

<style>
  .portfolio-page {
    display: flex;
    flex-direction: column;
    min-block-size: calc(100dvh - 10.5rem);
  }

  .state-center {
    flex: 1;
  }
</style>
