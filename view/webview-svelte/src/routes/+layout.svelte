<script>
    import SideMenu from "$lib/components/SideMenu.svelte";
    let { children } = $props();

    let menuItems = [
        { label: "Tasks", icon: "fa-solid fa-list-check", route: "/tasks" },
        { label: "Members", icon: "fa-solid fa-users", route: "/members" },
    ];
</script>

<SideMenu items={menuItems} />
<div class="ui" style="margin-top: 2rem; margin-left: 16rem; margin-right: 1rem;">
    {@render children()}
</div>
