<script lang="ts">
  import { sidebarWide, activeModule } from '$lib/stores';

  const modules = [
    { id: 'topics', label: 'Topics' },
    { id: 'members', label: 'Members' },
    { id: 'settings', label: 'Settings' }
  ];

  function toggle() {
    sidebarWide.update(v => !v);
  }
  function select(mod: string) {
    activeModule.set(mod as any);
  }
</script>

<aside class:wide={$sidebarWide} class="sidebar">
  <div class="top">
    <button class="toggle" on:click={toggle} aria-label="Toggle sidebar">{$sidebarWide ? '‹' : '›'}</button>
  </div>

  <div class="search">
    <input placeholder="Search..." />
  </div>

  <nav class="modules">
    {#each modules as m}
      <button class:selected={$activeModule===m.id} on:click={() => select(m.id)}>
        {$sidebarWide ? m.label : m.label[0]}
      </button>
    {/each}
  </nav>

  <div class="bottom">
    <button>Config</button>
  </div>
</aside>

<style>
.sidebar { width: var(--sidebar-width, 260px); transition: width .2s; background:#ffffff; border-right:1px solid #eee; display:flex; flex-direction:column; padding:0.5rem; box-sizing:border-box; }
.sidebar.wide { width: 260px; }
.sidebar:not(.wide) { width: 72px; }
.top { display:flex; justify-content:space-between; align-items:center; padding:0.5rem; }
.modules { display:flex; flex-direction:column; gap:0.25rem; padding:0.5rem 0; }
.modules button { background:transparent; border:none; padding:0.6rem; text-align:left; border-radius:6px; cursor:pointer; }
.modules button.selected { background:#eef; }
.search input { width:100%; padding:0.4rem; border-radius:6px; border:1px solid #ddd; box-sizing:border-box; }
.bottom { margin-top:auto; padding:0.5rem; }
.toggle { background:transparent; border:none; font-size:1.2rem; cursor:pointer; }
</style>