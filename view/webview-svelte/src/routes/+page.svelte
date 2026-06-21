<script lang="ts">
  import Sidebar from '$lib/components/Sidebar.svelte';
  import TopicsWorkspace from '$lib/components/TopicsWorkspace.svelte';
  import { sidebarWide } from '$lib/stores';
</script>

<div class="app">
  <Sidebar />
  <main class:wide={$sidebarWide}>
    <TopicsWorkspace />
  </main>
</div>

<style>
.app { display:flex; height:100vh; overflow:hidden; font-family:Inter, Avenir, Helvetica, Arial, sans-serif; }
main { flex:1; transition: padding .2s; padding: 0; background:#f6f7fb; box-sizing:border-box }
main.wide { padding-left:0; }
</style>
