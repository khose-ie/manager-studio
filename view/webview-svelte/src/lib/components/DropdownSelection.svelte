<script>
    import { ClickEvent } from "../events/clickEvent.js";

    /**
     * @brief Manages click events to determine whether a click occurred inside the dropdown component.
     * This class encapsulates the logic for tracking click events and determining whether a click
     * occurred inside the dropdown component. It provides methods to set the click state and to check
     * whether a click occurred inside the component, allowing for more precise control over the
     * dropdown menu's visibility based on user interactions.
     */
    let clickEvent = new ClickEvent();

    let {
        // Represents the default text to be displayed on the dropdown button when no item is selected.
        // This property allows developers to customize the placeholder text shown on the button, providing
        // a clear indication to users that they need to make a selection from the dropdown menu.
        text = "",

        // Represents the size of the dropdown button, which can be set to predefined values such
        // as "small", "medium", or "large". This property allows developers to adjust the visual
        // appearance of the dropdown button to better fit the design of their application and improve
        // user experience.
        size = "",

        // Defined to enable a search functionality within the dropdown menu, allowing users to
        // quickly filter and find specific items in the dropdown list by typing keywords.
        fluidable = false,

        // Defined to enable a search functionality within the dropdown menu, allowing users to
        // quickly filter and find specific items in the dropdown list by typing keywords.
        searchable = false,

        // Defined to allow the currently selected item to be deselected by clicking on it again,
        // providing a way for users to clear their selection if needed.
        cancelable = false,

        // Defined to show an icon on each item in the dropdown menu, using the icon specified in
        // each item, allowing for a more visually informative dropdown menu.
        showItemIcon = false,

        // Defined to show a mark on each item in the dropdown menu, using a colored circular
        // label based on the color specified in each item, providing an additional visual cue for
        // each item in the dropdown menu.
        showItemMark = false,

        // Defined to show the image on each item in the dropdown menu.
        showItemImage = false,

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
            {
                text: "ITEM 1",
                icon: "",
                color: "red",
                image: "https://fomantic-ui.com/images/avatar/small/jenny.jpg",
            },
            {
                text: "ITEM 2",
                icon: "",
                color: "blue",
                image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
            },
        ],
    } = $props();

    /**
     * @brief Represents the state of the dropdown component, including the displayed text, selected
     * state, and selected index.
     * This state object is used to manage the internal state of the dropdown component, allowing for
     * reactive updates to the component's appearance and behavior based on user interactions and
     * changes to the selected state and index.
     */
    // svelte-ignore state_referenced_locally
    let component = $state({ text, selected, selectedIndex });
    $effect(() => updateComponent(selected, selectedIndex));

    /**
     * @brief Updates the state of the dropdown component based on the selected state and index.
     * This function is responsible for updating the component's state, including the displayed text,
     * selected state, and selected index, based on the provided parameters. It is called whenever
     * the selected state or index changes, ensuring that the component's appearance and behavior are
     * consistent with the current selection.
     * @param {boolean} selected
     * @param {number} selectedIndex
     */
    function updateComponent(selected, selectedIndex) {
        component.text = selected ? items[selectedIndex].text : text;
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

<!-- HTML definition for the dropdown component. -->
<div
    class="ui {fluidable ? 'fluid' : size} {searchable ? 'search' : ''} selection dropdown"
    style="transform: none;"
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
    <input type="hidden" name="user" />
    <i class="dropdown icon"></i>

    <!-- The search input is conditionally rendered based on the `searchable` prop  -->
    {#if searchable && status.menuVisible}
        <input
            class="search"
            tabindex="0"
            style="width: 100%;"
            type="text"
            placeholder={component.selected ? items[component.selectedIndex].text : "Search..."}
            bind:value={status.searchText}
            onclick={(e) => clickEvent.setSkipReaction(true)}
        />
    {:else if component.selected}
        <div class="text">
            {#if showItemIcon}
                <i
                    class="{items[component.selectedIndex].icon} circular label"
                    style="color: {items[component.selectedIndex].color}"
                ></i>
            {/if}
            {#if showItemMark}
                <div class="ui {items[component.selectedIndex].color} empty circular label"></div>
            {/if}
            {#if showItemImage}
                <img
                    class="ui mini avatar image"
                    src={items[component.selectedIndex].image}
                    alt="avatar"
                />
            {/if}
            {items[component.selectedIndex].text}
        </div>
    {:else}
        <div class="text">{text}</div>
    {/if}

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
                    {#if showItemImage}
                        <img class="ui mini avatar image" src={item.image} alt="avatar" />
                    {/if}
                    <span class="text">{item.text}</span>
                </div>
            {/if}
        {/each}
    </div>
</div>
