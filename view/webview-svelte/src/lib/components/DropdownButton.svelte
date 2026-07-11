<script>
    import { onMount } from "svelte";

    /**
     * @brief Represents the properties of the DropdownButton component.
     * This object defines the various properties that can be passed to the DropdownButton component, including the button's text, icon, size, color, search functionality, and the items to be displayed in the dropdown menu. These properties allow for customization of the DropdownButton's appearance and behavior, enabling
     * developers to create a versatile and reusable dropdown button component that can be easily integrated into different parts of the application with varying configurations.
     */
    let {
        text = "Dropdown",
        icon = "",
        size = "",
        color = "",

        // Defined to show a search input in the dropdown menu, allowing users to filter the items based on their input.
        search = false,

        // Defined to switch the button color to the selected item color when an item is selected, providing a visual indication of the current selection.
        switchButtonColor = false,

        // Defined to show an icon on the button when an item is selected, using the icon specified in the selected item, enhancing the visual representation of the selection.
        showIcon = false,

        // Defined to show a mark on the button when an item is selected, using a colored circular label based on the color specified in the selected item, providing an additional visual cue for the selection.
        showMark = false,

        // Defined to show an icon on each item in the dropdown menu, using the icon specified in each item, allowing for a more visually informative dropdown menu.
        showItemIcon = false,

        // Defined to show a mark on each item in the dropdown menu, using a colored circular label based on the color specified in each item, providing an additional visual cue for each item in the dropdown menu.
        showItemMark = false,

        // Represents the selected state of the dropdown button, indicating whether an item is currently selected or not. This property is used to determine the appearance of the button and the dropdown menu based on the selection state.
        selected = false,

        // Represents the index of the currently selected item in the dropdown menu. This property is used to track which item is selected and to update the button's appearance accordingly when a selection is made.
        selectedIndex = 0,

        // Represents the list of items to be displayed in the dropdown menu, where each item is an object containing properties such as `text`, `icon`, and `color`. This property allows for dynamic generation of the dropdown menu based on the provided items, enabling developers to easily customize the options available in the dropdown menu.
        items = [
            { text: "ITEM 1", icon: "", color: "green" },
            { text: "ITEM 2", icon: "", color: "blue" },
        ],
    } = $props();

    /**
     * @brief The initial state of the component, used for resetting the component to its default state when needed.
     * This object stores the initial values of the component's properties, allowing for easy reinitialization when the user deselects an item or wants to reset the dropdown button to its original state.
     */
    // svelte-ignore state_referenced_locally
    let initial = { text, icon, size, color, selected, selectedIndex };

    /**
     * @brief Represents the visibility state of the dropdown menu.
     * This state determines whether the dropdown menu is currently visible or hidden.
     */
    let menuVisible = $state(false);

    /**
     * @brief Toggles the visibility of the menu.
     * If the menu is currently visible, it will be hidden.
     * If the menu is currently hidden, it will be made visible.
     */
    function switchMenuVisible() {
        menuVisible = menuVisible === false ? true : false;
    }

    /**
     * @brief Disables the visibility of the menu.
     * This function sets the menu visibility state to hidden, effectively closing the menu if it is currently open.
     */
    function disableMenuVisible() {
        menuVisible = false;
    }

    /**
     * @brief Represents the search text input by the user in the dropdown menu's search field.
     * This state is used to filter the items displayed in the dropdown menu based on the user's
     */
    let searchText = $state("");

    /**
     * @brief Represents the click event state for the dropdown menu, tracking whether a click occurred inside the component and whether the menu should remain visible.
     * This state is used to manage the behavior of the dropdown menu in response to user interactions, ensuring that the menu remains open when appropriate and closes when the user clicks outside of it or presses the Escape key.
     */
    let clickEvent = { clickedInside: false, keepDropdownVisible: false };

    /**
     * @brief Initializes the click event state to its default values.
     * This function resets the `clickedInside` and `keepDropdownVisible` properties to `false`, indicating that no click has occurred inside the component and the menu should not remain visible.
     * This function is called after each click on the body to ensure that the dropdown menu behaves correctly in response to user interactions, allowing it to close when the user clicks outside of it or presses the Escape key.
     */
    function clickEvent_initialize() {
        clickEvent.clickedInside = false;
        clickEvent.keepDropdownVisible = false;
    }

    /**
     * @brief Sets the click event state to indicate that a click occurred inside the component.
     * This function sets the `clickedInside` property of the `clickEvent` object to `true`, indicating that a click event happened within the component.
     */
    function clickEvent_clickedInside() {
        clickEvent.clickedInside = true;
    }

    /**
     * @brief Sets the click event state to indicate that the dropdown menu should remain visible.
     * This function sets the `keepDropdownVisible` property of the `clickEvent` object to `true`, indicating that the dropdown menu should stay visible.
     */
    function clickEvent_keepDropdownVisible() {
        clickEvent.keepDropdownVisible = true;
    }

    /**
     * @brief Initializes the component's state based on the initial values defined in the `initial` object.
     * This function sets the component's properties such as `text`, `icon`, `size`, `color`, `selected`, and `selectedIndex` to their initial values, allowing the component
     */
    function initializeComponent() {
        text = initial.selected ? items[initial.selectedIndex].text : initial.text;
        icon = initial.icon;
        size = initial.size;
        color =
            initial.selected && switchButtonColor
                ? items[initial.selectedIndex].color
                : initial.color;
        selected = initial.selected;
        selectedIndex = initial.selectedIndex;
        searchText = "";
    }

    /**
     * @brief Updates the component's state based on the selected menu item.
     * This function takes the index of the selected menu item as a parameter and updates the component's properties such as `text`, `icon`, `size`, `color`, `selected`, and `selectedIndex` accordingly. It also resets the search text to an empty string, allowing the dropdown menu to reflect the new selection and return to its default state for future interactions.
     * @param {number} index - The index of the menu item to select.
     */
    function updateComponent(index) {
        // Update button properties based on the selected menu item.
        text = items[index].text;
        icon = initial.icon;
        size = initial.size;
        color = switchButtonColor ? items[index].color : initial.color;

        // Update selected state.
        selected = true;
        selectedIndex = index;

        // Reset search text.
        searchText = "";
    }

    /**
     * @brief Switches the selection of the dropdown menu based on the provided index.
     * This function checks if the currently selected index is the same as the provided index. If it is, the component is reinitialized to its default state. If it is not, the component
     * is updated to reflect the new selection based on the provided index. This allows the user to toggle between selecting an item and deselecting it by clicking on the same item again.
     * @param {number} index - The index of the menu item to select.
     */
    function switchSelection(index) {
        selected && selectedIndex === index ? initializeComponent() : updateComponent(index);
    }

    /**
     * @brief Lifecycle method that is called when the component is mounted to the DOM.
     * This function initializes the component's state by calling the `initializeComponent` function, ensuring
     * that the component is set up with the correct initial values when it is first rendered.
     */
    onMount(initializeComponent);
</script>

<!-- Global events listen. -->

<svelte:body
    onclick={() =>
        clickEvent.clickedInside === false
            ? menuVisible === true && disableMenuVisible()
            : clickEvent_initialize()}
/>

<svelte:window
    onkeydown={(e) => {
        e.key === "Escape" && menuVisible === true && disableMenuVisible();
        e.key === "Enter" && clickEvent.clickedInside === false
            ? menuVisible === true && disableMenuVisible()
            : clickEvent_initialize();
    }}
/>

<!-- HTML definition of the DropdownButton component. -->
<div
    class="ui {size} {color} floating {icon !== '' && 'labeled icon'}  dropdown button"
    role="button"
    tabindex="0"
    onclick={(e) => {
        clickEvent_clickedInside();
        clickEvent.keepDropdownVisible == false && switchMenuVisible();
    }}
    onkeydown={(e) =>
        e.key === "Enter" &&
        (clickEvent_clickedInside(),
        clickEvent.keepDropdownVisible == false && switchMenuVisible())}
>
    <!-- Shows an icon if the `icon` prop is provided. -->
    {#if icon !== ""}
        <i class="ui icon {icon}"></i>
    {/if}

    <!-- Shows the button text and an optional mark or icon based on the `selected`, `showIcon`, 
            and `showMark` props. -->
    <span class="text">
        {#if selected}
            {#if showIcon}
                <i
                    class="{items[selectedIndex].icon} circular label"
                    style="color: {items[selectedIndex].color}"
                ></i>
            {:else if showMark}
                <div class="ui small {items[selectedIndex].color} empty circular label"></div>
            {/if}
        {/if}
        {text}
    </span>

    <!-- Dropdown menu definition. -->
    <!-- The menu is conditionally rendered based on the `menuVisible` state. -->
    <!-- The menu will send keepDropdownVisible to the parent component in click event or keybaord 
            event, if any child component want to close the menu, they shall do this in it's own 
            event handler like onclick, onkeydown. -->
    <div
        class="menu transition {menuVisible ? 'visible' : 'hidden'}"
        style="display: {menuVisible ? 'block' : 'none'};"
        role="button"
        tabindex="0"
        onclick={() => clickEvent_keepDropdownVisible()}
        onkeydown={(e) => clickEvent_keepDropdownVisible()}
    >
        <!-- Shows a search input if the `search` prop is true. -->
        {#if search}
            <div class="ui left icon input">
                <i class="ui icon fa-solid fa-magnifying-glass"></i>
                <input type="text" name="search" placeholder="Search..." bind:value={searchText} />
            </div>

            <div class="divider"></div>
        {/if}

        <!-- Iterates over the items and displays each one in the dropdown menu. -->
        {#each items as item, index}
            {#if searchText === "" || item.text.toLowerCase().includes(searchText.toLowerCase())}
                <div
                    class="item {selected && selectedIndex == index ? 'active selected' : ''}"
                    role="button"
                    tabindex="0"
                    onclick={() => (switchSelection(index), disableMenuVisible())}
                    onkeydown={(e) =>
                        e.key === "Enter" && (switchSelection(index), disableMenuVisible())}
                >
                    {#if showItemIcon}
                        <i class="{item.icon} circular label" style="color: {item.color}"></i>
                    {/if}
                    {#if showItemMark}
                        <div class="ui {item.color} empty circular label"></div>
                    {/if}
                    <span class="text" style="margin-right: 2rem;">{item.text}</span>
                </div>
            {/if}
        {/each}
    </div>
</div>
