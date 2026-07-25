<script>
    import DropdownButton from "$lib/components/DropdownButton.svelte";
    import DropdownSelection from "$lib/components/DropdownSelection.svelte";
    import DropdownMultipleSelection from "$lib/components/DropdownMultipleSelection.svelte";
    import TaskTable from "./TaskTable.svelte";
    import Task from "./[id]/Task.svelte";
    import { tasksList } from "$lib/api";

    let { tasks = [] } = $props();
</script>

<div class="ui grid">
    <div class="row">
        <div class="two wide column">
            <div style="font-size:x-large; font-weight:bold;">Topics</div>
        </div>

        <div class="ten wide column">
            <div class="ui fluid action input">
                <input type="text" value="" />
                <button class="ui small teal right labeled icon button">
                    <i class="icon fa-solid fa-plus"></i>
                    Create
                </button>
            </div>
        </div>
        <div class="column">
            <div class="ui buttons">
                <button class="ui teal button" title="List view">
                    <i class="fa-solid fa-list"></i>
                </button>
                <button class="ui teal button" title="Kanban view">
                    <i class="fa-solid fa-table-columns"></i>
                </button>
                <button class="ui teal button" title="Timeline view">
                    <i class="fa-solid fa-chart-gantt"></i>
                </button>
            </div>
        </div>
    </div>

    <div class="row">
        <div class="three wide column">
            <DropdownButton
                icon="fa-solid fa-filter"
                text="Status"
                searchable
                showItemIcon
                switchColor
                switchIcon
                selected
                selectedIndex={1}
                items={[
                    { text: "To do", color: "gray", icon: "fa-solid fa-user" },
                    { text: "Not Ready", color: "green", icon: "fa-solid fa-filter" },
                    { text: "In Progress", color: "blue", icon: "fa-solid fa-sort" },
                    { text: "Closed", color: "red", icon: "fa-solid fa-sort" },
                ]}
            />
        </div>
        <div class="five wide column">
            <DropdownSelection
                fluidable
                searchable
                showItemImage
                items={[
                    {
                        text: "Highest",
                        icon: "fa-solid fa-angles-up",
                        color: "red",
                        image: "https://fomantic-ui.com/images/avatar/small/jenny.jpg",
                    },
                    {
                        text: "High",
                        icon: "fa-solid fa-angle-up",
                        color: "red",
                        image: "https://fomantic-ui.com/images/avatar/small/jenny.jpg",
                    },
                    {
                        text: "Medium",
                        icon: "fa-solid fa-bars",
                        color: "orange",
                        image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                    },
                    {
                        text: "Low",
                        icon: "fa-solid fa-angle-down",
                        color: "blue",
                        image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                    },
                    {
                        text: "Lowest",
                        icon: "fa-solid fa-angles-down",
                        color: "blue",
                        image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                    },
                ]}
            />
        </div>

        <div class="eight wide column">
            <DropdownMultipleSelection
                color="teal"
                fluidable
                searchable
                switchColor
                showItemIcon
                items={[
                    {
                        text: "To do",
                        color: "gray",
                        icon: "fa-solid fa-user",
                        image: "https://fomantic-ui.com/images/avatar/small/jenny.jpg",
                    },
                    {
                        text: "Not Ready",
                        color: "green",
                        icon: "fa-solid fa-filter",
                        image: "https://fomantic-ui.com/images/avatar/small/jenny.jpg",
                    },
                    {
                        text: "In Progress",
                        color: "blue",
                        icon: "fa-solid fa-sort",
                        image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                    },
                    {
                        text: "Closed",
                        color: "red",
                        icon: "fa-solid fa-sort",
                        image: "https://fomantic-ui.com/images/avatar/small/elliot.jpg",
                    },
                ]}
            />
        </div>
    </div>

    <div class="row">
        <div class="column">
            <TaskTable datas={tasks} />
        </div>
    </div>
</div>
