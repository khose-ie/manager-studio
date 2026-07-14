<script>
    import { onMount } from "svelte";
    import { ClickEvent } from "$lib/events/clickEvent.js";

    onMount(() => updateComponent(selected, selectedIndex));

    /**
     * @brief Represents the click event state for the dropdown menu, tracking whether a click occurred
     * inside the component and whether the menu should remain visible.
     */
    let clickEvent = new ClickEvent();

    /**
     * @brief Represents the properties of the DropdownButton component.
     */
    let {
        text = "",
        icon = "",
        size = "",
        color = "",

        // Defined to enable a search functionality within the dropdown menu, allowing users to
        // quickly filter and find specific items in the dropdown list by typing keywords.
        fluidable = false,

        // Defined to show a search input in the dropdown menu, allowing users to filter the items
        // based on their input.
        searchable = false,

        // Defined to allow the currently selected item to be deselected by clicking on it again,
        // providing a way for users to clear their selection if needed.
        cancelable = false,

        // Defined to show an icon on the button when an item is selected, using the icon
        // specified in the selected item, enhancing the visual representation of the selection.
        showIcon = false,

        // Defined to show a mark on the button when an item is selected, using a colored circular
        // label based on the color specified in the selected item, providing an additional visual
        // cue for the selection.
        showMark = false,

        // Defined to switch the button color to the selected item color when an item is selected,
        // providing a visual indication of the current selection.
        switchColor = false,

        // Defined to switch the button icon to the selected item icon when an item is selected,
        // providing a visual indication of the current selection.
        switchIcon = false,

        // Defined to show an icon on each item in the dropdown menu, using the icon specified in
        // each item, allowing for a more visually informative dropdown menu.
        showItemIcon = false,

        // Defined to show a mark on each item in the dropdown menu, using a colored circular
        // label based on the color specified in each item, providing an additional visual cue for
        // each item in the dropdown menu.
        showItemMark = false,

        // Represents the selected state of the dropdown button, indicating whether an item is
        // currently selected or not. This property is used to determine the appearance of the
        // button and the dropdown menu based on the selection state.
        selected = $bindable(false),

        // Represents the index of the currently selected item in the dropdown menu. This property
        // is used to track which item is selected and to update the button's appearance
        // accordingly when a selection is made.
        selectedIndex = $bindable(0),

        // Represents the list of items to be displayed in the dropdown menu, where each item is
        // an object containing properties such as `text`, `icon`, and `color`. This property
        // allows for dynamic generation of the dropdown menu based on the provided items, enabling
        // developers to easily customize the options available in the dropdown menu.
        items = [
            { text: "ITEM 1", icon: "", color: "green" },
            { text: "ITEM 2", icon: "", color: "blue" },
        ],
    } = $props();

    /**
     * @brief Represents the state of the DropdownButton component, including properties such as
     * `text`, `icon`, `color`, `selected`, and `selectedIndex`. This state is used to manage the
     * current appearance and behavior of the dropdown button based on the selected item and other
     * properties.
     */
    // svelte-ignore state_referenced_locally
    let component = $state({ text, icon, color, selected, selectedIndex });
    $effect(() => updateComponent(selected, selectedIndex));

    /**
     * @brief Updates the state of the DropdownButton component based on the selected state and
     * selected index. This function is responsible for updating the button's text, icon, color,
     * and selection state based on the currently selected item in the dropdown menu.
     * @param {boolean} selected
     * @param {number} selectedIndex
     */
    function updateComponent(selected, selectedIndex) {
        component.text = selected ? items[selectedIndex].text : text;
        component.icon = selected && switchIcon ? items[selectedIndex].icon : icon;
        component.color = selected && switchColor ? items[selectedIndex].color : color;
        component.selected = selected;
        component.selectedIndex = selectedIndex;
    }

    /**
     * @brief Represents the visibility state of the dropdown menu.
     * This state determines whether the dropdown menu is currently visible or hidden.
     */
    let status = $state({ menuVisible: false, searchText: "" });

    /**
     * @brief Toggles the visibility of the menu.
     * If the menu is currently visible, it will be hidden.
     * If the menu is currently hidden, it will be made visible.
     */
    function switchMenuVisible() {
        status.menuVisible = status.menuVisible === false ? true : false;
        status.searchText = "";
    }

    /**
     * @brief Disables the visibility of the menu.
     * This function sets the menu visibility state to hidden, effectively closing the menu if it
     * is currently open.
     */
    function disableMenuVisible() {
        status.menuVisible = false;
        status.searchText = "";
    }

    /**
     * @brief Switches the selection of the dropdown menu based on the provided index.
     * This function checks if the currently selected index is the same as the provided index.
     * If it is, the component is reinitialized to its default state. If it is not, the component
     * is updated to reflect the new selection based on the provided index. This allows the user to
     * toggle between selecting an item and deselecting it by clicking on the same item again.
     * @param {number} index - The index of the menu item to select.
     */
    function switchSelection(index) {
        component.selected && component.selectedIndex === index
            ? updateComponent(false, 0)
            : updateComponent(true, index);
    }
</script>

<!-- Global events listen. -->

<svelte:body
    onclick={() =>
        clickEvent.clickedInside() === false
            ? status.menuVisible === true && disableMenuVisible()
            : clickEvent.initialize()}
/>

<svelte:window
    onkeydown={(e) => {
        e.key === "Escape" && status.menuVisible === true && disableMenuVisible();
        e.key === "Enter" && clickEvent.clickedInside() === false
            ? status.menuVisible === true && disableMenuVisible()
            : clickEvent.initialize();
    }}
/>

<!-- HTML definition of the DropdownButton component. -->
<div
    class="ui {fluidable ? 'fluid' : size} {component.color} floating {icon !== '' &&
        'labeled icon'}  dropdown button"
    role="button"
    tabindex="0"
    onclick={(e) => {
        clickEvent.setClickedInside();
        clickEvent.skipReaction() === false && switchMenuVisible();
    }}
    onkeydown={(e) =>
        e.key === "Enter" &&
        (clickEvent.setClickedInside(), clickEvent.skipReaction() === false && switchMenuVisible())}
>
    <!-- Shows an icon if the `icon` prop is provided. -->
    {#if icon !== ""}
        <i class="ui icon {component.icon}"></i>
    {/if}

    <!-- Shows the button text and an optional mark or icon based on the `selected`, `showIcon`, 
            and `showMark` props. -->
    <span class="text">
        {#if component.selected}
            {#if showIcon}
                <i
                    class="{items[component.selectedIndex].icon} circular label"
                    style="color: {items[component.selectedIndex].color}"
                ></i>
            {:else if showMark}
                <div
                    class="ui small {items[component.selectedIndex].color} empty circular label"
                ></div>
            {/if}
        {/if}
        {component.text}
    </span>

    <!-- Dropdown menu definition. -->
    <!-- The menu is conditionally rendered based on the `menuVisible` state. -->
    <!-- The menu will send keepDropdownVisible to the parent component in click event or keybaord 
            event, if any child component want to close the menu, they shall do this in it's own 
            event handler like onclick, onkeydown. -->
    <div
        class="menu transition {status.menuVisible ? 'visible' : 'hidden'}"
        style="display: {status.menuVisible ? 'block' : 'none'};"
        role="button"
        tabindex="-1"
        onclick={() => clickEvent.setSkipReaction(true)}
        onkeydown={(e) => clickEvent.setSkipReaction(true)}
    >
        <!-- Shows a search input if the `searchable` prop is true. -->
        {#if searchable}
            <div class="ui left icon input">
                <i class="ui icon fa-solid fa-magnifying-glass"></i>
                <input
                    type="text"
                    name="search"
                    placeholder="Search..."
                    bind:value={status.searchText}
                />
            </div>

            <div class="divider"></div>
        {/if}

        <!-- Iterates over the items and displays each one in the dropdown menu. -->
        {#each items as item, index}
            {#if status.searchText === "" || item.text
                    .toLowerCase()
                    .includes(status.searchText.toLowerCase())}
                <div
                    class="item {component.selected && component.selectedIndex == index
                        ? 'active selected'
                        : ''}"
                    role="button"
                    tabindex="0"
                    onclick={() =>
                        (index !== component.selectedIndex || cancelable) &&
                        (switchSelection(index), disableMenuVisible())}
                    onkeydown={(e) =>
                        e.key === "Enter" &&
                        (index !== component.selectedIndex || cancelable) &&
                        (switchSelection(index), disableMenuVisible())}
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
