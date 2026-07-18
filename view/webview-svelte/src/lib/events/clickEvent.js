/**
 * @brief This module defines the ClickEvent class, which manages click events for dropdown 
 * components.
 * The ClickEvent class encapsulates the logic for tracking click events and determining whether 
 * a click occurred inside the dropdown component. It provides methods to set the click state and 
 * to check whether a click occurred inside the component, allowing for more precise control over 
 * the dropdown menu's visibility based on user interactions. 
 * @module ClickEvent
 */
export class ClickEvent {
    /**
     * @brief Represents the state of a click event, tracking whether a click occurred inside the 
     * component and whether the menu should remain visible. This class provides methods to set the 
     * click state and to check whether a click occurred inside the component, allowing for more 
     * precise control over the dropdown menu's visibility based on user interactions.
     */
    #clickedInside;

    /**
     * @brief Represents whether the dropdown menu should remain visible based on user interactions. 
     * This property is used to determine whether the menu should stay open or be closed when a 
     * click event occurs, allowing for more precise control over the dropdown menu's behavior.
     */
    #skipReaction;

    constructor() {
        this.#clickedInside = false;
        this.#skipReaction = false;
    }

    /**
     * @brief Initializes the click event state, resetting both the clickedInside and skipReaction
     * properties to their default values. This method is typically called when the dropdown menu is 
     * closed or when a new interaction begins, ensuring that the click event state is properly reset 
     * for the next user interaction.
     */
    initialize() {
        this.#clickedInside = false;
        this.#skipReaction = false;
    }

    /**
     * @brief Sets the clickedInside property to true, indicating that a click event occurred inside the
     * dropdown component. This method is typically called when a click event is detected within the 
     * component, allowing the dropdown menu to remain open or to react appropriately based on the 
     * user's interaction.
     */
    setClickedInside() {
        this.#clickedInside = true;
    }

    /**
     * @brief Sets the skipReaction property, indicating whether the dropdown menu should ignore
     * the next click event. This method is typically called when a specific interaction requires
     * the dropdown menu to remain open or closed regardless of the user's click. The skipReaction
     * property allows for more precise control over the dropdown menu's behavior based on user 
     * interactions.
     * @param {boolean} skipReaction
     */
    setSkipReaction(skipReaction) {
        this.#skipReaction = skipReaction;
    }

    /**
     * @brief Checks whether a click event occurred inside the dropdown component.
     * This method is typically called to determine whether the dropdown menu should remain open
     * or be closed based on the user's interaction.
     * @returns {boolean} True if a click event occurred inside the dropdown component, false otherwise.
     */
    clickedInside() {
        return this.#clickedInside;
    }

    /**
     * @brief Checks whether a click event occurred outside the dropdown component.
     * This method is typically called to determine whether the dropdown menu should be closed
     * based on the user's interaction.
     * @returns {boolean} True if a click event occurred outside the dropdown component, false otherwise.
     */
    clickedOutside() {
        return !this.#clickedInside;
    }

    /**
     * @brief Checks whether the dropdown menu should ignore the next click event.
     * This method is typically called to determine whether the dropdown menu should remain open
     * or be closed regardless of the user's click.
     * @returns {boolean} True if the dropdown menu should ignore the next click event, false otherwise.
     */
    skipReaction() {
        return this.#skipReaction;
    }
}
