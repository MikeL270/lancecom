<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import Icon from "@iconify/svelte";
  import ItemChip from "./ItemChip.svelte";
  import type { Tag, Institution } from "../ts/generated/models";

  interface Props {
    tags: Tag[];
    institutions?: Institution[];
    selectedTagIds?: SvelteSet<number>;
    selectedInstitutionIds?: SvelteSet<number>;
    search?: string;
    placeholder?: string;
    onsearch?: (
      query: string,
      tagIds: number[],
      institutionIds: number[],
    ) => void;
    onchange?: () => void;
  }

  let {
    tags,
    institutions = [],
    selectedTagIds = new SvelteSet<number>(),
    selectedInstitutionIds = new SvelteSet<number>(),
    search = $bindable(""),
    placeholder = "",
    onsearch,
    onchange,
  }: Props = $props();

  function partitionByIds<T extends { id: number }>(
    items: T[],
    selected: SvelteSet<number>,
  ) {
    const available: T[] = [];
    const chosen: T[] = [];
    for (const item of items) {
      (selected.has(item.id) ? chosen : available).push(item);
    }
    return { available, chosen };
  }

  let appliedSearch = $state("");

  let tagPartition = $derived.by(() => partitionByIds(tags, selectedTagIds));
  let institutionPartition = $derived.by(() =>
    partitionByIds(institutions, selectedInstitutionIds),
  );

  function applyTag(id: number) {
    selectedTagIds.add(id);
    onchange?.();
  }

  function removeTag(id: number) {
    selectedTagIds.delete(id);
    onchange?.();
  }

  function clearSearch() {
    search = "";
    appliedSearch = "";
    onchange?.();
  }

  function applyInstitution(id: number) {
    selectedInstitutionIds.add(id);
    onchange?.();
  }

  function removeInstitution(id: number) {
    selectedInstitutionIds.delete(id);
    onchange?.();
  }

  function clearFilters() {
    selectedTagIds.clear();
    selectedInstitutionIds.clear();
    clearSearch();
  }

  function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    appliedSearch = search;
    onsearch?.(search, [...selectedTagIds], [...selectedInstitutionIds]);
  }
</script>

<div>
  <div class="row wrap filter-controls">
    <div>
      <button class="no-margin">
        Institutions
        <Icon icon="gridicons:dropdown"></Icon>
      </button>
      <menu class="no-wrap">
        {#if institutionPartition.available.length === 0}
          <li class="italic">No more institutions</li>
        {:else}
          {#each institutionPartition.available as ins (ins.id)}
            <li>
              <a
                href="#{ins.name}"
                onclick={(e) => {
                  e.preventDefault();
                  applyInstitution(ins.id);
                }}
              >
                {#if ins.logo_url}
                  <img class="tiny" alt={ins.name} src={ins.logo_url} />
                {:else}
                  <Icon icon="mdi:domain" />
                {/if}
                <span>{ins.name}</span>
              </a>
            </li>
          {/each}
        {/if}
      </menu>
    </div>
    <div>
      <button class="no-margin">
        Tags
        <Icon icon="gridicons:dropdown"></Icon>
      </button>
      <menu class="no-wrap">
        {#if tagPartition.available.length === 0}
          <li class="italic">No more tags</li>
        {:else}
          {#each tagPartition.available as tag (tag.id)}
            <li>
              <a
                href="#{tag.name}"
                onclick={(e) => {
                  e.preventDefault();
                  applyTag(tag.id);
                }}
              >
                <Icon icon={tag.icon} />
                <span>{tag.name}</span>
              </a>
            </li>
          {/each}
        {/if}
      </menu>
    </div>
    <div>
      <button class="tertiary no-margin" onclick={clearFilters}>
        <Icon icon="fluent-mdl2:clear-filter" />
        Clear Filters</button
      >
    </div>
    <form class="search" onsubmit={handleSubmit}>
      <nav class="no-space">
        <div class="max field border prefix left-round no-margin">
          <Icon icon="material-symbols:search" />
          <input type="text" id="search" bind:value={search} {placeholder} />
        </div>
        <button type="submit" class="large right-round">Search</button>
      </nav>
    </form>
  </div>
  <div
    class="grid no-space round no-scroll active-filters surface-container-low"
  >
    <div
      class="surface-container-high center-align middle-align left-round active-filters-label"
    >
      <Icon icon="akar-icons:filter" style="margin-right: 4%" height="1.25em" />
      <span class="no-wrap">Active Filters:</span>
    </div>
    <div class="row wrap tiny-padding active-filters-chips">
      {#if appliedSearch}
        <ItemChip
          item={{
            id: -1,
            name: `"${appliedSearch}"`,
            icon: "material-symbols:search",
          }}
          closable
          onclick={clearSearch}
        />
      {/if}

      {#each institutionPartition.chosen as ins (ins.id)}
        <ItemChip
          item={ins}
          closable
          onclick={() => removeInstitution(ins.id)}
        />
      {/each}
      {#each tagPartition.chosen as tag (tag.id)}
        <ItemChip item={tag} closable onclick={() => removeTag(tag.id)} />
      {/each}
    </div>
  </div>
</div>

<style>
  .filter-controls {
    gap: 0.5rem;
  }

  .active-filters {
    min-block-size: 3rem;
    margin: 0% 0% 1% 0%;
    grid-template-columns: auto 1fr;
  }

  .active-filters-label {
    padding-inline: 1rem;
  }

  .search {
    inline-size: clamp(16rem, 35vw, 32rem);
    margin-inline-start: auto;
  }

  .active-filters-chips {
    min-inline-size: 0;
  }

  @media (max-width: 600px) {
    .active-filters-chips {
      flex-wrap: nowrap;
      overflow-x: auto;
      scrollbar-width: none;
      -webkit-mask-image: linear-gradient(
        to right,
        black calc(100% - 1.5rem),
        transparent
      );
      mask-image: linear-gradient(
        to right,
        black calc(100% - 1.5rem),
        transparent
      );
    }

    .active-filters-chips::-webkit-scrollbar {
      display: none;
    }

    .active-filters-chips :global(.chip) {
      flex-shrink: 0;
    }

    .search {
      order: -1;
      flex: 1 0 100%;
      inline-size: 100%;
      margin-inline-start: 0;
    }
  }

  menu a > :global(svg),
  menu a > img {
    inline-size: 1.25rem;
    flex-shrink: 0;
  }
</style>
