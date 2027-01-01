<script lang="ts">
  import favicon from "$lib/assets/favicon.ico";
  let { children } = $props();
  import logo from "$lib/assets/logo.webp";
  import Icon from "@iconify/svelte";
  import { page } from "$app/state";
  import { registerCustomIcons } from "../ts/icons";
  import "../app.css";

  registerCustomIcons();

  const routes = [
    {
      location: "/",
      name: "Home",
      icon: "material-symbols:home-rounded",
    },
    {
      location: "/qualifications",
      name: "Qualifications",
      icon: "tdesign:education-filled",
    },
    {
      location: "/portfolio",
      name: "Portfolio",
      icon: "ant-design:project-filled",
    },
    {
      location: "/bio",
      name: "Bio",
      icon: "material-symbols:person",
    },
  ];

  let date = $state(new Date().getFullYear());

  let isDark = $state(true);

  $effect(() => {
    isDark = document.body.classList.contains("dark");
  });

  const toggleTheme = () => {
    isDark = !isDark;

    if (isDark) {
      document.body.classList.add("dark");
      document.body.classList.remove("light");
    } else {
      document.body.classList.add("light");
      document.body.classList.remove("dark");
    }
  };
</script>

<svelte:head>
  <link rel="icon" href={favicon} />
</svelte:head>
<header class="primary-container tiny-padding">
  <nav class="wrap center-align">
    <a href="/" class="row transparent">
      <img src={logo} alt="Lance Computer Logo" height="44" />
      <h5 class="m l">Michael B. Lance</h5>
    </a>
    <div class="max l"></div>
    <div>
      <nav class="tabbed small background">
        {#each routes as route}
          <a
            href={route.location}
            class:primary={page.url.pathname === route.location}
          >
            <Icon icon={route.icon} width="1.25rem" />
            <span class="m l">{route.name}</span>
          </a>
        {/each}
      </nav>
    </div>
    <button
      class="circle transparent"
      onclick={toggleTheme}
      aria-label="Toggle theme"
    >
      {#if isDark}
        <Icon icon="material-symbols:light-mode-rounded" width="1.5rem" />
      {:else}
        <Icon icon="material-symbols:dark-mode-rounded" width="1.5rem" />
      {/if}
    </button>
  </nav>
</header>
<main class="max scroll vertical-padding">
  {#key page.url.pathname}
    <section class="responsive auto-margin page active bottom">
      {@render children()}
    </section>
  {/key}
</main>
<footer class="row wrap center-align small-padding">
  <span>&copy; 2023 - {date} Michael B. Lance. All rights reserved.</span>
  <a
    target="_blank"
    rel="noopener noreferrer"
    href="https://github.com/MikeL270"
  >
    <Icon icon="mdi:github" width="1.5rem" />
  </a>
  <a
    target="_blank"
    rel="noopener noreferrer"
    href="https://www.linkedin.com/in/michael-lance-579714408"
  >
    <Icon icon="akar-icons:linkedin-box-fill" width="1.5rem" />
  </a>
  <a
    target="_blank"
    rel="noopener noreferrer"
    href="https://www.instagram.com/michaelwave443/"
  >
    <Icon icon="akar-icons:instagram-fill" width="1.5rem" />
  </a>
  <a
    target="_blank"
    rel="noopener noreferrer"
    href="https://www.facebook.com/profile.php?id=61589429966153"
  >
    <Icon icon="akar-icons:facebook-fill" width="1.5rem" />
  </a>
  <a
    target="_blank"
    rel="noopener noreferrer"
    href="https://orcid.org/0009-0007-9011-2952"
  >
    <Icon icon="thesvg-color:orcid" width="1.5rem" />
  </a>
</footer>

<style>
  footer {
    min-block-size: 0;
  }
</style>
