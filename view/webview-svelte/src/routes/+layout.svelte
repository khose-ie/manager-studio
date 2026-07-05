<script>
    import SideMenu from '$lib/components/SideMenu.svelte';
	let { children } = $props();
</script>

<SideMenu/>
{@render children()}
