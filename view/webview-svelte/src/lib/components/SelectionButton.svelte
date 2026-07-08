<script>
    let { icon = "fa-solid fa-circle-chevron-down", text = "Select", search = false } = $props();

    const menuVisableStatus = [
        { isVisable: false, menu: { status: "hidden", display: "none" } },
        { isVisable: true, menu: { status: "visible", display: "block" } },
    ];

    const items = [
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
    ];

    // svelte-ignore state_referenced_locally
    let shownButtonState = $state({ icon: icon, text: text, color: "black" });

    let InsideClicked = false;

    let menuVisable = $state(0);
    let selectedItem = $state({ selected: false, index: 0 });

    function onClickInside() {
        InsideClicked = true;
        return true;
    }

    /**
     * @param {(() => any) | null | undefined} [callback]
     */
    function onClickOutside(callback) {
        InsideClicked == false && callback != null && callback();
        InsideClicked = false;
    }

    function switchMenuVisable() {
        menuVisable = menuVisable == 0 ? 1 : 0;
    }

    function disableMenuVisable() {
        menuVisable = 0;
    }

    /**
     * @param {number} index - The index of the item whose selection status is to be switched.
     */
    function switchMenuSelection(index) {
        if (index == selectedItem.index && selectedItem.selected) {
            selectedItem.selected = false;
            selectedItem.index = 0;
            shownButtonState.icon = icon;
            shownButtonState.text = text;
        } else {
            selectedItem.selected = true;
            selectedItem.index = index;
            shownButtonState.icon = items[index].icon;
            shownButtonState.text = items[index].text;
        }
    }
</script>

<svelte:body onclick={() => onClickOutside(disableMenuVisable)} />
<svelte:window onkeydown={(e) => e.key === "Escape" && disableMenuVisable} />

<div
    class="ui small floating labeled icon dropdown button"
    role="button"
    tabindex="0"
    onclick={() => onClickInside() && switchMenuVisable()}
    onkeydown={(e) => e.key === "Enter" && switchMenuVisable()}
>
    <i class="ui icon {icon}"></i>

    <span class="text">
        {#if selectedItem.selected}
            <div class="ui small {items[selectedItem.index].color} empty circular label"></div>
        {/if}
        {shownButtonState.text}
    </span>

    <div
        class="menu transition {menuVisableStatus[menuVisable].menu.status}"
        style="display: {menuVisableStatus[menuVisable].menu.display};"
    >
        {#if search}
            <div class="header">Search Issues</div>

            <div class="ui left icon input">
                <!-- <i class="ui icon fa-solid fa-magnifying-glass"></i> -->
                <input type="text" name="search" placeholder="Search..." />
            </div>
        {/if}

        <div class="header">
            <i class="tags icon"></i>
            Tag Label
        </div>

        <div class="divider"></div>

        {#each items as item, index}
            <div
                class="item {selectedItem.selected && selectedItem.index == index
                    ? 'active selected'
                    : ''}"
                role="button"
                tabindex="0"
                onclick={() => onClickInside() && switchMenuSelection(index)}
                onkeydown={(e) => e.key === "Enter" && switchMenuSelection(index)}
            >
                <div class="ui {item.color} empty circular label"></div>
                <span class="text" style="margin-right: 2rem;">{item.text}</span>
            </div>
        {/each}
    </div>
</div>
