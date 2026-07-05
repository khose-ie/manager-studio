<script>
    import { page } from "$app/state";

    const items = [
        { label: "Topics", icon: "headphones", route: "/topics" },
        { label: "Tasks", icon: "tasks", route: "/tasks" },
        { label: "Milestone", icon: "calendar check", route: "/milestone" },
        { label: "Members", icon: "address card", route: "/members" },
    ];

    /**
     * @brief Represents the settings menu item.
     * Contains the label, icon, and route for the settings page.
     */
    const settingsItem = { label: "Settings", icon: "cog", route: "/settings" };

    /**
     * @brief Represents the current pathname of the page.
     * Used to determine the active state of menu items.
     */
    let pathname = page.url.pathname;

    /**
     * @brief Checks if the given route is active based on the current pathname.
     * @param route The route to check against the current pathname.
     * @returns {boolean} True if the route is active, false otherwise.
     */
    let isActive = (/** @type {string} */ route) => {
        return pathname === route || pathname.startsWith(route + "/");
    };

</script>

<div class="ui left fixed vertical menu">
    <!-- Logo Section -->
    <div class="item">
        <img class="ui mini image" src="/favicon.png" alt="Logo" />
    </div>

    <!-- Search Section -->
    <div class="item">
        <div class="ui input">
            <input type="text" placeholder="Search..." />
            <!-- <i class="icon search"></i> -->
        </div>
    </div>

    <!-- Menu Items Section -->
    {#each items as item}
        <a
            href={item.route}
            class="item"
            class:active={isActive(item.route)}
            role="button"
            tabindex="0"
        >
            <span>
                <i class="icon {item.icon}"></i>
                {item.label}
            </span>
        </a>
    {/each}

    <!-- Settings Section -->
    <a
        href={settingsItem.route}
        class="item"
        class:active={isActive(settingsItem.route)}
        role="button"
        tabindex="0"
    >
        <span>
            <i class="icon {settingsItem.icon}"></i>
            {settingsItem.label}
        </span>
    </a>
</div>
