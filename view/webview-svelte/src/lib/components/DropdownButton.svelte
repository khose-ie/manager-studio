<script>
    let {
        text = "Select",
        icon = "fa-solid fa-circle-chevron-down",
        color = "",
        size = "tiny",
        useSearch = false,
        useIcon = false,
        useColorSwitch = false,
        useItemIcon = false,
        useItemMark = false,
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
        selected = false,
        selectedIndex = 0,
    } = $props();

    /**
     * @brief Represents the click event state for the selection button.
     * It keeps track of whether a click occurred inside the component and whether the menu should remain visible.
     */
    let clickEvent = { clickedInside: false, keepMenuVisible: false };

    /**
     * @brief Initializes the click event state to its default values.
     * This function resets the `clickedInside` and `keepMenuVisible` properties to `false`, indicating that no click has occurred inside the component and the menu should not remain visible.
     */
    function initializeClickEvent() {
        clickEvent.clickedInside = false;
        clickEvent.keepMenuVisible = false;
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
     * This function sets both the `clickedInside` and `keepMenuVisible` properties of the `clickEvent` object to `true`, indicating that a click event happened within the component and the menu should stay visible.
     */
    function setClickEventKeepMenuVisible() {
        clickEvent.clickedInside = true;
        clickEvent.keepMenuVisible = true;
    }

    /**
     * @brief Defines the styles for the menu based on its visibility state.
     * The array contains two objects representing the menu being visible or hidden.
     * Each object has an `isVisible` property indicating the visibility state and a `menu` property containing the corresponding CSS styles.
     */
    const menuVisibleStyles = [
        { isVisible: false, menu: { status: "hidden", display: "none" } },
        { isVisible: true, menu: { status: "visible", display: "block" } },
    ];

    /**
     * @brief Represents the current visibility state of the menu.
     * It is an index referring to the `menuVisibleStyles` array, indicating whether the menu is visible or hidden.
     */
    let menuVisible = $state(0);

    /**
     * @brief Toggles the visibility of the menu.
     * If the menu is currently visible, it will be hidden.
     * If the menu is currently hidden, it will be made visible.
     */
    function switchMenuVisible() {
        menuVisible = menuVisible == 0 ? 1 : 0;
    }

    /**
     * @brief Disables the visibility of the menu.
     * This function sets the menu visibility state to hidden, effectively closing the menu if it is currently open.
     */
    function disableMenuVisible() {
        menuVisible = 0;
    }

    /**
     * @brief Represents the status of the component.
     * It keeps track of the button text, whether an item is selected, and the index of the selected item.
     * This state is used to manage the visual representation and behavior of the selection button component.
     */
    // svelte-ignore state_referenced_locally
    let componentStatus = $state({
        buttonText: selected ? items[selectedIndex].text : text,
        buttonColor: useColorSwitch ? (selected ? items[selectedIndex].color : color) : color,
        searchValue: "",
        selected: selected,
        selectedItemIndex: selectedIndex,
    });

    /**
     * @brief Initializes the status of the component to its initial state.
     * This function restores the button text, selected state, and selected item index to their initial values.
     */
    function initializeComponentStatus() {
        componentStatus.buttonText = selected ? items[selectedIndex].text : text;
        componentStatus.buttonColor = useColorSwitch ? (selected ? items[selectedIndex].color : color) : color;
        componentStatus.searchValue = "";
        componentStatus.selected = selected;
        componentStatus.selectedItemIndex = selectedIndex;
    }

    /**
     * @brief Updates the status of the component based on the selected item index.
     * This function sets the button text to the text of the selected item,
     * marks the component as selected, and updates the selected item index.
     * @param {number} index
     */
    function updateComponentStatus(index) {
        componentStatus.buttonText = items[index].text;
        componentStatus.buttonColor = useColorSwitch ? items[index].color : color;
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
        clickEvent.clickedInside == false && disableMenuVisible();
        initializeClickEvent();
    }}
/>

<!-- This section handles global keydown events on the window object.
     It listens for the "Escape" key and disables the menu visibility when the key is pressed. -->
<svelte:window onkeydown={(e) => e.key === "Escape" && disableMenuVisible()} />

<div
    class="ui {size} {componentStatus.buttonColor} floating
            {useIcon === true ? 'labeled icon' : ''} selection dropdown"
    role="button"
    tabindex="0"
    onclick={(e) => {
        clickEvent.keepMenuVisible == false && switchMenuVisible();
        setClickEventInside();
    }}
    onkeydown={(e) => e.key === "Enter" && switchMenuVisible()}
>
    <!-- This section renders the button that triggers the dropdown menu.
         It displays the icon and the button text.
         If an item is selected, it shows a circular label indicating the selection. -->
    {#if useIcon === true}
        <i class="ui icon {icon}"></i>
    {/if}

    <span class="text">
        {#if componentStatus.selected}
            {#if useItemIcon}
                <i
                    class="{items[componentStatus.selectedItemIndex].icon} circular label"
                    style="color: {items[componentStatus.selectedItemIndex].color}"
                ></i>
            {:else if useItemMark && !useColorSwitch}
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
        class="menu transition {menuVisibleStyles[menuVisible].menu.status}"
        style="display: {menuVisibleStyles[menuVisible].menu.display};"
    >
        <!-- This section handles the search functionality within the dropdown menu.
             If the `search` prop is true, it renders a search input field.
             Clicking inside the search input sets the click event state to keep the menu visible. -->
        {#if useSearch}
            <div class="ui left icon input">
                <i class="ui icon fa-solid fa-magnifying-glass"></i>
                <input
                    type="text"
                    name="search"
                    placeholder="Search..."
                    bind:value={componentStatus.searchValue}
                    onclick={() => setClickEventKeepMenuVisible()}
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
                    {:else if useItemMark}
                        <div class="ui {item.color} empty circular label"></div>
                    {/if}

                    <span class="text" style="margin-right: 2rem;">{item.text}</span>
                </div>
            {/if}
        {/each}
    </div>
</div>
