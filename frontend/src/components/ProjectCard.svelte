<script lang="ts">
  import type { Project } from "../ts/generated/Project";
  import Icon from "@iconify/svelte";
  import { tick } from "svelte";
  import { goto } from "$app/navigation";

  export let project: Project;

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

<article class="no-padding border no-scroll project-card">
  <div class="grid no-space card-grid">
    <div class="s5 m6 card-media">
      {#if project.cover_image_url}
        <img
          class="responsive"
          src={project.cover_image_url}
          alt={project.name}
        />
      {:else}
        <Icon class="responsive" icon="ix:no-image" />
      {/if}
    </div>
    <div class="s7 m6 small-padding vertical card-body">
      <div class="max card-copy">
        <h5 class="small bold truncate">{project.name}</h5>
        <p class="card-brief">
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
      {#if project.cover_image_url}
        <img
          class="responsive extra top-round"
          src={project.cover_image_url}
          alt={project.name}
        />
      {/if}
      <div class="row wrap middle-align left-align small-padding no-margin">
        <p class="bold">
          Started: {new Date(project.start_date).toLocaleString("en-US", {
            year: "numeric",
          })}
        </p>
        {#if project.end_date != null}
          <p class="bold">
            Completed: {new Date(project.end_date as string).toLocaleString(
              "en-US",
              {
                year: "numeric",
              },
            )}
          </p>
        {/if}
      </div>
      {#if project.description}
        <div class="padding surface-container-high round left-align">
          {@html project.description}
        </div>
      {/if}
    </section>
  </dialog>
</article>

<style>
  .project-card {
    block-size: 13rem;
  }

  .card-grid {
    block-size: 100%;
  }

  .card-media {
    block-size: 100%;
    overflow: hidden;
  }

  .card-media img {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }

  .card-body {
    block-size: 100%;
    min-inline-size: 0;
  }

  .card-copy {
    min-block-size: 0;
    overflow: hidden;
  }

  .card-brief {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    overflow: hidden;
  }
</style>
