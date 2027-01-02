<script lang="ts">
  import { onMount } from "svelte";
  import { fetchProjects, fetchProjectById, ApiError } from "../ts/api/client";
  import type { Paginated } from "../ts/generated/pagination";
  import ProjectCard from "../components/ProjectCard.svelte";
  import ProjectPage from "../components/ProjectPage.svelte";
  import type { ProjectDetail, ProjectStub } from "../ts/generated/models";

  let options = $state({ limit: 3, offset: 0 });
  let error = $state<string | null>(null);

  let projects = $state<Paginated<ProjectStub> | null>(null);
  let project: ProjectDetail | null = $state(null);
  let pageOpen = $state(false);

  onMount(async () => {
    await getLatestProjects();
  });

  async function getLatestProjects() {
    error = null;
    try {
      projects = await fetchProjects(options);
    } catch (e) {
      error =
        e instanceof ApiError
          ? `Error ${e.status}: ${e.message}`
          : "Unable to reach the server.";
    }
  }

  async function openProject(id: number) {
    error = null;
    try {
      project = await fetchProjectById(id);
    } catch (e) {
      error =
        e instanceof ApiError
          ? `Error ${e.status}: ${e.message}`
          : "Unable to reach the server.";
    }

    pageOpen = true;
  }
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
          Senior at Argonne National Laboratory in the Performance Engineering
          Group of the Argonne Leadership Comupting Facility for the summer of
          2026. Interested in high performance computing and scientific
          software.
        </shield-font>
      </p>
    </div>
  </article>
  <article class="s12 l6 medium-elevate surface-container round padding">
    <h3>Recent Projects</h3>
    {#if projects && projects.items.length > 0}
      <div>
        {#each projects?.items as project}
          <ProjectCard {project} onopen={() => openProject(project.id)} />
        {/each}
      </div>
    {/if}
  </article>
</div>
<ProjectPage project={project as ProjectDetail} bind:open={pageOpen} />

<style>
  .about-photo {
    flex: 1 1 20rem;
    object-position: 50% 25%;
  }
</style>
