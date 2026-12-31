<script lang="ts">
  import { tick } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import Icon from "@iconify/svelte";
  import TagChip from "./TagChip.svelte";
  import type { Tag } from "../ts/generated/models";

  interface Props {
    tags: Tag[];
    selectedIds?: SvelteSet<number>;
    search?: string;
    placeholder?: string;
    onsearch?: (query: string, tagIds: number[]) => void;
    onchange?: () => void;
  }

  let {
    tags,
    selectedIds = new SvelteSet<number>(),
    search = $bindable(""),
    placeholder = "",
    onsearch,
    onchange,
  }: Props = $props();

  let selectedId = $state(-1);

  let availableTags = $derived(tags.filter((t) => !selectedIds.has(t.id)));
  let selectedTags = $derived(tags.filter((t) => selectedIds.has(t.id)));

  function applyTag() {
    if (selectedId === -1) return;
    selectedIds.add(selectedId);
    tick().then(() => {
      selectedId = -1;
    });

    onchange?.();
  }

  function removeTag(id: number) {
    selectedIds.delete(id);
    onchange?.();
  }

  function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    onsearch?.(search, [...selectedIds]);
  }
</script>

<div>
  <form onsubmit={handleSubmit}>
    <nav class="no-space">
      <div class="max field border prefix left-round">
        <Icon icon="material-symbols:search" />
        <input type="text" id="search" bind:value={search} {placeholder} />
      </div>
      <button type="submit" class="large right-round">Search</button>
    </nav>
  </form>
  <div class="row wrap small-padding">
    <div class="field label suffix round border">
      <select bind:value={selectedId} id="tag-selector" onchange={applyTag}>
        <option value={-1} disabled hidden>Apply Tags...</option>
        {#each availableTags as tag (tag.id)}
          <option value={tag.id}>{tag.name}</option>
        {/each}
      </select>
      <label for="tag-selector">Tags</label>
      <Icon icon="gridicons:dropdown"></Icon>
    </div>
    {#each selectedTags as tag (tag.id)}
      <TagChip {tag} onclick={() => removeTag(tag.id)}></TagChip>
    {/each}
  </div>
</div>
