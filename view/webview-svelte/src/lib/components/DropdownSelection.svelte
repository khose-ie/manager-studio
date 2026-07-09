<script>
    let {
        icon = "fa-solid fa-circle-chevron-down",
        text = "Select",
        search = true,
        useItemIcon = false,
        items = [
            {
                text: "To-do",
                icon: "fa-solid fa-circle-chevron-down",
                color: "gray",
            },
            {
                text: "Not-Ready",
                icon: "fa-solid fa-circle-chevron-down",
                color: "red",
            },
            {
                text: "In-Progress",
                icon: "fa-solid fa-circle-chevron-down",
                color: "blue",
            },
            {
                text: "Done",
                icon: "fa-solid fa-circle-chevron-down",
                color: "green",
            },
        ],
    } = $props();

    /**
     * @brief Represents the click event state for the selection button.
     * It keeps track of whether a click occurred inside the component and whether the menu should remain visible.
     */
    let clickEvent = { clickedInside: false, keepMenuVisable: false };

    /**
     * @brief Initializes the click event state to its default values.
     * This function resets the `clickedInside` and `keepMenuVisable` properties to `false`, indicating that no click has occurred inside the component and the menu should not remain visible.
     */
    function initializeClickEvent() {
        clickEvent.clickedInside = false;
        clickEvent.keepMenuVisable = false;
    }

    /**
     * @brief Sets the click event state to indicate that a click occurred inside the component.
     * This function sets the `clickedInside` property of the `clickEvent` object to `true`, indicating that a click event happened within the component.
     */
    function setClickEventInside() {
        clickEvent.clickedInside = true;
    }

    /**
     * @brief Sets the click event state to indicate that a click occurred inside the component and the menu should remain visible.
     * This function sets both the `clickedInside` and `keepMenuVisable` properties of the `clickEvent` object to `true`, indicating that a click event happened within the component and the menu should stay visible.
     */
    function setClickEventKeepMenuVisable() {
        clickEvent.clickedInside = true;
        clickEvent.keepMenuVisable = true;
    }

    /**
     * @brief Defines the styles for the menu based on its visibility state.
     * The array contains two objects representing the menu being visible or hidden.
     * Each object has an `isVisable` property indicating the visibility state and a `menu` property containing the corresponding CSS styles.
     */
    const menuVisableStyles = [
        { isVisable: false, menu: { status: "hidden", display: "none" } },
        { isVisable: true, menu: { status: "visible", display: "block" } },
    ];

    /**
     * @brief Represents the current visibility state of the menu.
     * It is an index referring to the `menuVisableStyles` array, indicating whether the menu is visible or hidden.
     */
    let menuVisable = $state(0);

    /**
     * @brief Toggles the visibility of the menu.
     * If the menu is currently visible, it will be hidden.
     * If the menu is currently hidden, it will be made visible.
     */
    function switchMenuVisable() {
        menuVisable = menuVisable == 0 ? 1 : 0;
    }

    /**
     * @brief Disables the visibility of the menu.
     * This function sets the menu visibility state to hidden, effectively closing the menu if it is currently open.
     */
    function disableMenuVisable() {
        menuVisable = 0;
    }

    /**
     * @brief Represents the status of the component.
     * It keeps track of the button text, whether an item is selected, and the index of the selected item.
     * This state is used to manage the visual representation and behavior of the selection button component.
     */
    // svelte-ignore state_referenced_locally
    let componentStatus = $state({
        buttonText: text,
        searchValue: "",
        selected: false,
        selectedItemIndex: 0,
    });

    /**
     * @brief Initializes the status of the component to its initial state.
     * This function restores the button text, selected state, and selected item index to their initial values.
     */
    function initializeComponentStatus() {
        componentStatus.buttonText = text;
        componentStatus.searchValue = "";
        componentStatus.selected = false;
        componentStatus.selectedItemIndex = 0;
    }

    /**
     * @brief Updates the status of the component based on the selected item index.
     * This function sets the button text to the text of the selected item,
     * marks the component as selected, and updates the selected item index.
     * @param {number} index
     */
    function updateComponentStatus(index) {
        componentStatus.buttonText = items[index].text;
        componentStatus.searchValue = "";
        componentStatus.selected = true;
        componentStatus.selectedItemIndex = index;
    }

    /**
     * @brief Switches the selection status of the item at the specified index.
     * @param {number} index - The index of the item whose selection status is to be switched.
     * If the item at the specified index is already selected, the component status is initialized.
     * Otherwise, the component status is updated to reflect the selection of the item at the specified index.
     */
    function switchMenuSelection(index) {
        componentStatus.selected && index == componentStatus.selectedItemIndex
            ? initializeComponentStatus()
            : updateComponentStatus(index);
    }
</script>

<!-- This section handles global click events on the body element.
     It checks if a click occurred outside the component and disables the menu visibility if necessary.
     It also initializes the click event state after each click on the body. -->
<svelte:body
    onclick={() => {
        clickEvent.clickedInside == false && disableMenuVisable();
        initializeClickEvent();
    }}
/>

<!-- This section handles global keydown events on the window object.
     It listens for the "Escape" key and disables the menu visibility when the key is pressed. -->
<svelte:window onkeydown={(e) => e.key === "Escape" && disableMenuVisable()} />

<div
    class="ui small floating labeled icon dropdown button"
    role="button"
    tabindex="0"
    onclick={() => {
        clickEvent.keepMenuVisable == false && switchMenuVisable();
        setClickEventInside();
    }}
    onkeydown={(e) => e.key === "Enter" && switchMenuVisable()}
>
    <!-- This section renders the button that triggers the dropdown menu.
         It displays the icon and the button text.
         If an item is selected, it shows a circular label indicating the selection. -->
    <i class="ui icon {icon}"></i>
    <span class="text">
        {#if componentStatus.selected}
            {#if useItemIcon}
                <i
                    class="{items[componentStatus.selectedItemIndex].icon} circular label"
                    style="color: {items[componentStatus.selectedItemIndex].color}"
                ></i>
            {:else}
                <div
                    class="ui small {items[componentStatus.selectedItemIndex]
                        .color} empty circular label"
                ></div>
            {/if}
        {/if}
        {componentStatus.buttonText}
    </span>

    <!-- This section renders the dropdown menu.
         It contains the menu items and handles their visibility and transition styles. -->
    <div
        class="menu transition {menuVisableStyles[menuVisable].menu.status}"
        style="display: {menuVisableStyles[menuVisable].menu.display};"
    >
        <!-- This section handles the search functionality within the dropdown menu.
             If the `search` prop is true, it renders a search input field.
             Clicking inside the search input sets the click event state to keep the menu visible. -->
        {#if search}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div class="ui left icon input" onclick={() => setClickEventKeepMenuVisable()}>
                <i class="ui icon fa-solid fa-magnifying-glass"></i>
                <input
                    type="text"
                    name="search"
                    placeholder="Search..."
                    bind:value={componentStatus.searchValue}
                />
            </div>
        {/if}

        <div class="divider"></div>

        <!-- This section renders the list of items in the dropdown menu.
             Each item is displayed with a circular label and text.
             The active and selected item is highlighted.
             Clicking an item sets it as the selected item and updates the component status. -->
        {#each items as item, index}
            {#if componentStatus.searchValue === "" || item.text
                    .toLowerCase()
                    .includes(componentStatus.searchValue.toLowerCase())}
                <div
                    class="item {componentStatus.selected &&
                    componentStatus.selectedItemIndex == index
                        ? 'active selected'
                        : ''}"
                    role="button"
                    tabindex="0"
                    onclick={() => {
                        setClickEventInside();
                        switchMenuSelection(index);
                    }}
                    onkeydown={(e) => e.key === "Enter" && switchMenuSelection(index)}
                >
                    {#if useItemIcon}
                        <i class="{item.icon} circular label" style="color: {item.color}"></i>
                    {:else}
                        <div class="ui {item.color} empty circular label"></div>
                    {/if}

                    <span class="text" style="margin-right: 2rem;">{item.text}</span>
                </div>
            {/if}
        {/each}
    </div>
</div>
