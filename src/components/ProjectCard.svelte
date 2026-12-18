<script lang="ts">
  import type { projectEntry } from "../ts/types";
  import Icon from "@iconify/svelte";
  import { tick } from "svelte";
  import { goto } from "$app/navigation";

  export let project: projectEntry;

  export let open: boolean = false;

  export let redirect: string | null = null;

  let dialogElement: HTMLDialogElement;

  function openDialog() {
    dialogElement?.showModal();
  }

  function closeDialog() {
    dialogElement?.close();

    if (redirect != undefined) {
      goto(redirect);
    }
  }

  $: if (open) {
    tick().then(() => {
      openDialog();
    });
  }
</script>

<article class="no-padding border no-scroll">
  <div class="grid no-space">
    <div class="s5 m6">
      {#if project.image}
        <img
          class="small-height responsive"
          src={project.image}
          alt={project.name}
        />
      {:else}
        <Icon class="small-height responsive" icon="ix:no-image" />
      {/if}
    </div>
    <div class="s7 m6 small-padding vertical">
      <div class="max">
        <h5 class="small bold truncate">{project.name}</h5>
        <p
          style="-webkit-line-clamp: 3; display: -webkit-box; -webkit-box-orient: vertical; overflow: hidden;"
        >
          {project.brief}
        </p>
      </div>
      <nav class="small-margin top-margin">
        <button class="border round" onclick={openDialog}>Read More</button>
      </nav>
    </div>
  </div>

  <dialog bind:this={dialogElement} class="max no-padding scroll">
    <header class="fixed primary-container">
      <nav>
        <button
          onclick={closeDialog}
          class="transparent circle"
          aria-label="Close dialog"
        >
          <Icon icon="ant-design:close-circle-filled" width="1.5rem" />
        </button>
        <h5 class="small max truncate center-align">{project.name}</h5>
      </nav>
    </header>
    <section class="responsive padding">
      {#if project.image}
        <img
          class="responsive extra top-round"
          src={project.image}
          alt={project.name}
        />
      {/if}
      {#if project.tags?.length}
        <div
          class="row wrap middle-align left-align small-padding surface-container-lowest no-margin bottom-round"
        >
          {#each project.tags as tag}
            <div class="chip primary">
              <span class="bold">{tag}</span>
            </div>
          {/each}
        </div>
      {/if}
      <div class="row wrap middle-align left-align small-padding no-margin">
        <p class="bold">
          Started: {project.startDate.toLocaleString("en-US", {
            year: "numeric",
          })}
        </p>
        <p class="bold">
          Completed: {project.endDate.toLocaleString("en-US", {
            year: "numeric",
          })}
        </p>
      </div>
      {#if project.description}
        <div class="padding surface-container-high round left-align">
          {@html project.description}
        </div>
      {/if}
    </section>
  </dialog>
</article>
