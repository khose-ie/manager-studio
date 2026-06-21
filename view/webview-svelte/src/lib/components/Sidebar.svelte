<script lang="ts">
  import { onMount } from 'svelte';
  import { activeModule } from '$lib/stores';

  let width = 260;
  const minWidth = 120;
  const maxWidth = 560;
  let dragging = false;
  let startX = 0;
  let startWidth = 260;

  onMount(() => {
    try {
      const raw = localStorage.getItem('sidebarWidth');
      if (raw) {
        const v = Number(raw);
        if (!Number.isNaN(v)) width = Math.max(minWidth, Math.min(maxWidth, v));
      }
    } catch (e) {
      console.warn('failed to load sidebar width', e);
    }
  });

  function startDrag(e: MouseEvent) {
    e.preventDefault();
    dragging = true;
    startX = e.clientX;
    startWidth = width;
    window.addEventListener('mousemove', onDrag);
    window.addEventListener('mouseup', stopDrag);
    window.addEventListener('mouseleave', stopDrag);
  }
  function onDrag(e: MouseEvent) {
    if (!dragging) return;
    const delta = e.clientX - startX;
    const newWidth = Math.max(minWidth, Math.min(maxWidth, startWidth + delta));
    width = newWidth;
  }
  function stopDrag() {
    if (!dragging) return;
    dragging = false;
    try { localStorage.setItem('sidebarWidth', String(width)); } catch {}
    window.removeEventListener('mousemove', onDrag);
    window.removeEventListener('mouseup', stopDrag);
    window.removeEventListener('mouseleave', stopDrag);
  }

  function select(mod: string) {
    activeModule.set(mod as any);
  }

  const modules = [
    { id: 'topics', label: 'Topics' },
    { id: 'members', label: 'Members' },
    { id: 'settings', label: 'Settings' }
  ];

</script>

<aside class="sidebar" style="width: {width}px;">
  <div class="top">
    <div class="logo">OnTrack</div>
  </div>

  <div class="search">
    <input placeholder="Search..." />
  </div>

  <nav class="modules">
    {#each modules as m}
      <button class:selected={$activeModule===m.id} on:click={() => select(m.id)}>
        {m.label}
      </button>
    {/each}
  </nav>

  <div class="bottom">
    <button>Config</button>
  </div>

  <div class="resizer" on:mousedown={startDrag} aria-hidden="false" role="separator" aria-orientation="vertical" aria-label="Resize sidebar"></div>
</aside>

<style>
.sidebar { position:relative; background:#fff; border-right:1px solid #eee; display:flex; flex-direction:column; padding:0.5rem; box-sizing:border-box; min-width:120px; max-width:560px; }
.top { display:flex; justify-content:space-between; align-items:center; padding:0.5rem; }
.modules { display:flex; flex-direction:column; gap:0.25rem; padding:0.5rem 0; }
.modules button { background:transparent; border:none; padding:0.6rem; text-align:left; border-radius:6px; cursor:pointer; }
.modules button.selected { background:#eef; }
.search input { width:100%; padding:0.4rem; border-radius:6px; border:1px solid #ddd; box-sizing:border-box; }
.bottom { margin-top:auto; padding:0.5rem; }
.resizer { position:absolute; right:0; top:0; bottom:0; width:8px; cursor:col-resize; z-index:9999; }
.resizer::after { content:''; position:absolute; left:50%; top:0; transform:translateX(-50%); width:1px; height:100%; background:rgba(0,0,0,0.06); }
</style>