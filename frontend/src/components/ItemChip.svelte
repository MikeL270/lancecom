<script lang="ts">
  import type { Institution, Tag } from "../ts/generated/models";
  import Icon from "@iconify/svelte";
  import type { HTMLAttributes } from "svelte/elements";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
    item: Tag | Institution;
    closable?: boolean;
    onclick?: () => void;
  }

  let {
    item,
    closable = false,
    onclick,
    class: className = "",
    ...rest
  }: Props = $props();
</script>

<div class="chip {className}" {...rest}>
  {#if "icon" in item}
    <Icon icon={item.icon} />
  {:else if item.logo_url}
    <img class="chip-logo" src={item.logo_url} alt={item.name} />
  {:else}
    <Icon icon="mdi:domain" />
  {/if}
  <span class="tag-label">{item.name}</span>
  {#if closable}
    <button
      type="button"
      class="transparent circle remove-btn"
      {onclick}
      aria-label="Remove {item.name}"
    >
      <Icon icon="biskit:close" />
    </button>
  {/if}
</div>

<style>
  .chip > :global(svg:first-child),
  .chip-logo {
    inline-size: 1rem;
    block-size: 1rem;
    object-fit: contain;
  }

  .tag-label {
    font-size: 0.95rem;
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
