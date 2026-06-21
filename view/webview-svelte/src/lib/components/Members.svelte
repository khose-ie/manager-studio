<script lang="ts">
  import { onMount } from 'svelte';
  import { listMembers, addMember, removeMember } from '$lib/api';
  let members: any[] = [];
  let name = '';
  let role = '';

  onMount(async () => {
    members = await listMembers();
  });

  async function add() {
    if (!name) return;
    await addMember(name, role || 'PM');
    name = '';
    role = '';
    members = await listMembers();
  }

  async function del(id: number) {
    await removeMember(id);
    members = await listMembers();
  }
</script>

<div class="members">
  <div class="form">
    <input placeholder="Name" bind:value={name} />
    <input placeholder="Role" bind:value={role} />
    <button on:click={add}>Add</button>
  </div>

  <ul>
    {#each members as m}
      <li>
        <strong>{m.name}</strong> — {m.role}
        <button on:click={() => del(m.id)}>Remove</button>
      </li>
    {/each}
  </ul>
</div>

<style>
.members { padding: 0.5rem }
.form { display:flex; gap:0.5rem; margin-bottom:0.5rem }
input { padding:0.4rem }
button { padding:0.4rem }
</style>
