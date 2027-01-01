<script lang="ts">
  import type { ProjectDetail } from "../ts/generated/models";
  import { browser } from "$app/environment";
  import Icon from "@iconify/svelte";
  import DOMPurify from "dompurify";
  import { marked } from "marked";
  import ItemChip from "./ItemChip.svelte";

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

  function formatMonthYear(dateStr: string | null): string {
    if (!dateStr) return "Present";
    const [y, m, d] = dateStr.split("-").map(Number);
    return new Date(y, m - 1, d).toLocaleString("en-US", {
      month: "short",
      year: "numeric",
    });
  }

  let descriptionHtml = $derived(
    browser && project?.description
      ? DOMPurify.sanitize(marked.parse(project.description, { async: false }))
      : "",
  );
</script>

<dialog bind:this={dialogElement} class="max no-padding" onclose={close}>
  {#if project}
    <div class="vertical dialog-shell">
      <header class="primary-container">
        <nav>
          <h5 class="small max truncate center-align">Project Details</h5>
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
        </nav>
      </header>
      <div class="max scroll">
        <section class="responsive auto-margin padding">
          <div class="grid">
            <div class="s12 l5">
              {#if project.cover_image_url}
                <img
                  class="responsive medium-height medium-elevate round"
                  src={project.cover_image_url}
                  alt={project.name}
                />
              {:else}
                <Icon class="responsive" icon="ix:no-image" />
              {/if}
            </div>
            <div class="s12 l7 meta-col">
              <div>
                <h4 class="primary-text bold no-margin">{project.name}</h4>
                <p class="no-margin secondary-text">
                  {formatMonthYear(project.start_date)} - {formatMonthYear(
                    project?.end_date,
                  )}
                </p>
              </div>
              <div
                class="grid no-space no-margin round no-scroll employer-container surface-container-low"
              >
                <div
                  class="row surface-container-high center-align middle-align chip-label"
                >
                  <Icon icon="mdi:domain" height="1.15em" />
                  <span class="no-wrap">Employer</span>
                </div>
                <div
                  class="row wrap small-padding no-margin left-align middle-align chips"
                >
                  <ItemChip class="small-elevate" item={project.employer} />
                </div>
              </div>
              <div
                class="grid no-space no-margin round no-scroll employer-container surface-container-low"
              >
                <div
                  class="row surface-container-high center-align middle-align chip-label"
                >
                  <Icon icon="at-icons:tag" height="1.15em" />
                  <span class="no-wrap">Tags</span>
                </div>
                <div
                  class="row wrap small-padding no-margin left-align middle-align chips"
                >
                  {#if project.tags.length > 0}
                    {#each project.tags as tag (tag.id)}
                      <ItemChip class="small-elevate" item={tag} />
                    {/each}
                  {:else}
                    <span class="secondary-text small-text">None</span>
                  {/if}
                </div>
              </div>
              <div
                class="round no-scroll no-margin chip-container surface-container-low"
              >
                <div class="row surface-container-high chip-label">
                  <Icon icon="mdi:handshake-outline" height="1.15em" />
                  <span class="no-wrap">Project Sponsors</span>
                </div>
                <div class="row wrap padding no-margin chips">
                  {#if project.sponsors.length > 0}
                    {#each project.sponsors as sponsor (sponsor.id)}
                      <ItemChip class="small-elevate" item={sponsor} />
                    {/each}
                  {:else}
                    <span class="secondary-text small-text">None</span>
                  {/if}
                </div>
              </div>
            </div>
          </div>
          {#if project.description}
            <div
              class="padding surface-container-low round top-margin markdown-body"
            >
              {@html descriptionHtml}
            </div>
          {/if}
        </section>
      </div>
    </div>
  {/if}
</dialog>

<style>
  .dialog-shell {
    block-size: 100%;
  }

  img:hover {
    transform: scale(1.01);
  }

  .markdown-body :global(h1),
  .markdown-body :global(h2),
  .markdown-body :global(h3),
  .markdown-body :global(h4),
  .markdown-body :global(h5) {
    margin-block: 1rem 0.5rem;
    font-weight: 600;
  }

  .markdown-body :global(:first-child) {
    margin-block-start: 0;
  }

  .markdown-body :global(:last-child) {
    margin-block-end: 0;
  }

  .markdown-body :global(p) {
    margin-block: 0.75rem;
    line-height: 1.6;
  }

  .markdown-body :global(ul),
  .markdown-body :global(ol) {
    margin-block: 0.75rem;
    padding-inline-start: 1.5rem;
  }

  .markdown-body :global(ul) {
    list-style: disc;
  }

  .markdown-body :global(ol) {
    list-style: decimal;
  }

  .markdown-body :global(li + li) {
    margin-block-start: 0.25rem;
  }

  .markdown-body :global(code) {
    background: var(--surface-container-highest);
    padding: 0.15rem 0.35rem;
    border-radius: 0.25rem;
    font-size: 0.9em;
  }

  .markdown-body :global(pre) {
    background: var(--surface-container-highest);
    padding: 0.75rem 1rem;
    border-radius: 0.5rem;
    overflow-x: auto;
  }

  .markdown-body :global(pre code) {
    background: none;
    padding: 0;
  }

  .markdown-body :global(a) {
    color: var(--primary);
    text-decoration: underline;
  }

  .markdown-body :global(img) {
    max-inline-size: 100%;
    height: auto;
    border-radius: 0.75rem;
  }

  .meta-col {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .employer-container {
    grid-template-columns: auto 1fr;
    min-block-size: 3rem;
  }

  .employer-container > .chip-label {
    min-inline-size: 7.5rem;
  }

  .chip-label {
    padding: 0.5rem 1rem;
    gap: 0.4rem;
  }

  .chips {
    min-inline-size: 0;
    gap: 0.4rem;
  }

  .chips :global(.chip) {
    margin: 0;
  }

  @media (max-width: 600px) {
    .chips {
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

    .chips::-webkit-scrollbar {
      display: none;
    }

    .chips :global(.chip) {
      flex-shrink: 0;
    }
  }
</style>
