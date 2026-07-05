<script>
    import { page } from "$app/state";

    const items = [
        { label: "Topics", icon: "fa-solid fa-headphones", route: "/topics" },
        { label: "Tasks", icon: "fa-solid fa-list-check", route: "/tasks" },
        {
            label: "Milestones",
            icon: "fa-solid fa-map-location-dot",
            route: "/milestones",
        },
        { label: "Members", icon: "fa-solid fa-users", route: "/members" },
    ];

    /**
     * @brief Represents the settings menu item.
     * Contains the label, icon, and route for the settings page.
     */
    const settingsItem = { label: "Settings", icon: "fa-solid fa-gear", route: "/settings" };

    /**
     * @brief Represents the current pathname of the page.
     * Used to determine the active state of menu items.
     */
    let pathname = $state(page.url.pathname.toString());

    /**
     * Sets the active item.
     * @param {string} route - The route of the item to set as active.
     */
    let setActiveItem = (/** @type {string} */ route) => {
        pathname = route;
    };

    /**
     * Handles the keydown event for an item.
     * If the Enter key is pressed, it sets the item as active.
     * @param e - The keyboard event.
     * @param route - The route of the item to set as active.
     */
    let setActiveItemKeydown = (/** @type {KeyboardEvent} */ e, /** @type {string} */ route) => {
        if (e.key === "Enter") {
            e.preventDefault();
            setActiveItem(route);
        }
    };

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
            <!-- <i class="fa-solid fa-magnifying-glass"></i> -->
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
            onclick={() => setActiveItem(item.route)}
        >
            <span>
                <i class={item.icon}></i>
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
        onclick={() => setActiveItem(settingsItem.route)}
    >
        <span>
            <i class="fa-solid fa-gear"></i>
            {settingsItem.label}
        </span>
    </a>
</div>
