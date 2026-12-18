<script lang="ts">
  import { portfolioState } from "./portfolio/state.svelte";
  import { filterThreeNewest } from "../ts/filters";
  import type { projectEntry } from "../ts/types";
  import ProjectCard from "../components/ProjectCard.svelte";

  let newestProjects = $derived(
    filterThreeNewest(portfolioState.projects) as projectEntry[],
  );
</script>

<div class="grid">
  <article
    class="s12 l6 no-padding medium-elevate surface-container round no-scroll vertical"
  >
    <img
      class="responsive extra no-round top-round about-photo"
      src="/images/me.webp"
      alt="Me with a node from UWYO ARCC's beartooth cluster."
    />
    <div class="padding">
      <h3>About Me</h3>
      <p class="large-text">
        <shield-font>
          First student in the UWYO School of Computing's Applied Software
          Development program. Recently worked as a Computation Research Aide
          Senior at Argonne National Laboratory in the Performance and
          Engineering Group of the Argonne Leadership Comupting Facility for the
          summer of 2026. Interested in high performance computing and
          scientific software.
        </shield-font>
      </p>
    </div>
  </article>
  <article class="s12 l6 medium-elevate surface-container round padding">
    <h3>Recent Projects</h3>
    <div>
      {#each newestProjects as project}
        <ProjectCard {project} />
      {/each}
    </div>
  </article>
</div>

<style>
  .about-photo {
    flex: 1 1 20rem;
    object-position: 50% 25%;
  }
</style>
