<script lang="ts">
  import type { Tag } from "../ts/generated/models";
  import Icon from "@iconify/svelte";
  import type { HTMLAttributes } from "svelte/elements";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
    tag: Tag;
    onclick?: () => void;
  }

  let { tag, onclick, class: className = "", ...rest }: Props = $props();
</script>

<div class="chip medium {className}" {...rest}>
  <Icon icon={tag.icon} />
  <span class="tag-label">{tag.name}</span>
  <button
    type="button"
    class="transparent circle remove-btn"
    {onclick}
    aria-label="Remove {tag.name}"
  >
    <Icon icon="biskit:close" />
  </button>
</div>

<style>
  .tag-label {
    font-size: 1.25rem;
  }

  .remove-btn {
    block-size: auto;
    inline-size: auto;
    padding: 0.15rem;
    margin-inline-end: -0.25rem;
    color: inherit;
    transition:
      color 150ms ease,
      background-color 150ms ease;
  }

  .remove-btn:hover {
    color: var(--error);
  }
</style>
