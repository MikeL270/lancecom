<script lang="ts">
  import type { ProjectStub } from "../ts/generated/models";
  import Icon from "@iconify/svelte";

  interface Props {
    project: ProjectStub;
    onopen?: () => void;
  }

  let { project, onopen }: Props = $props();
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
      <div
        class="absolute bottom left right surface-variant project-title small-padding center-align"
      >
        <h5 class="small">{project.name}</h5>
      </div>
      <div
        class="absolute top left surface-container-highest bottom-round project-year"
      >
        <span
          class="tertiary-text
"
        >
          {project.start_date.slice(0, 4)}
        </span>
      </div>
    </div>
    <div class="s7 m6 medium-padding vertical card-body">
      <div class="max card-copy">
        <p class="card-brief">
          {project.brief}
        </p>
      </div>
      <button
        class="absolute bottom border round margin responsive"
        onclick={() => onopen?.()}>Read More</button
      >
    </div>
  </div>
</article>

<style>
  .project-title {
    opacity: 0.95;
    backdrop-filter: blur(4px);
    border-radius: 0px 0px 10px 10px !important;
  }

  .project-card {
    block-size: 13rem;
  }

  .project-year {
    backdrop-filter: blur(4px);
    font-size: 0.9rem;
    padding: 3px 12px;
    opacity: 0.75;
    border-radius: 0px 0px 10px 0px !important;
  }

  .card-grid {
    block-size: 100%;
    grid-template-rows: minmax(0, 1fr);
  }

  .card-media {
    position: relative;
    block-size: 100%;
    overflow: hidden;
  }

  .card-media img {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
    transition: transform 250ms ease;
  }

  .project-card:hover .card-media img {
    transform: scale(1.05);
  }

  .card-body {
    block-size: 100%;
    min-inline-size: 0;
  }

  .card-copy {
    display: flex;
    flex-direction: column;
    min-block-size: 0;
    overflow: hidden;
  }

  .card-brief {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 5;
    line-clamp: 5;
    flex: 1;
    min-block-size: 0;
    overflow-y: auto;
  }

  .card-brief::-webkit-scrollbar {
    inline-size: 0.4rem;
  }

  .card-brief::-webkit-scrollbar-thumb {
    background: var(--outline);
    border-radius: 1rem;
  }

  .card-brief::-webkit-scrollbar-button {
    display: none;
  }
</style>
