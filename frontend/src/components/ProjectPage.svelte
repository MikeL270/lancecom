<script lang="ts">
  import type { ProjectDetail } from "../ts/generated/models";
  import Icon from "@iconify/svelte";

  interface Props {
    project: ProjectDetail | null;
    open: boolean;
  }

  let { project = null, open = $bindable(false) }: Props = $props();

  let dialogElement: HTMLDialogElement;

  const close = () => (open = false);

  $effect(() => {
    if (open) {
      dialogElement?.showModal();
    } else if (dialogElement?.open) {
      dialogElement.close();
    }
  });
</script>

<dialog bind:this={dialogElement} class="max no-padding scroll" onclose={close}>
  {#if project}
    <header class="fixed primary-container">
      <nav>
        <button
          onclick={() => close()}
          class="transparent circle"
          aria-label="Close dialog"
        >
          <Icon
            icon="ant-design:close-circle-filled"
            width="1.5rem"
            style="color: #e81717"
          />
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
