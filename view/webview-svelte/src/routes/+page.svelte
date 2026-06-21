<script lang="ts">
  import Sidebar from '$lib/components/Sidebar.svelte';
  import TopicsWorkspace from '$lib/components/TopicsWorkspace.svelte';
</script>

<div class="app">
  <Sidebar />
  <main>
    <TopicsWorkspace />
  </main>
</div>

<style>
.app { display:flex; height:100vh; overflow:hidden; font-family:Inter, Avenir, Helvetica, Arial, sans-serif; }
main { flex:1; transition: padding .2s; padding: 0; background:#f6f7fb; box-sizing:border-box }
</style>
