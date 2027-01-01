<script lang="ts">
  import type { ProjectDetail } from "../ts/generated/models";
  import Icon from "@iconify/svelte";
  import { tick } from "svelte";
  import { goto } from "$app/navigation";

  export let project: ProjectDetail;

  let dialogElement: HTMLDialogElement;

  export let open: boolean = false;

  export let redirect: string | null = null;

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

<dialog
  bind:this={dialogElement}
  class="max no-padding scroll"
  onclose={() => (open = false)}
>
  {#if project}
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
  {/if}
</dialog>
