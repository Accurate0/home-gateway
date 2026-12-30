local STATES = { on = "ON", off = "OFF" }

local function mireds(kelvin)
	if kelvin == nil or kelvin <= 0 then
		return nil
	end

	return math.floor(1000000 / kelvin + 0.5)
end

local function hex(rgb)
	if type(rgb) ~= "table" or #rgb ~= 3 then
		return nil
	end

	return { hex = string.format("#%02x%02x%02x", rgb[1], rgb[2], rgb[3]) }
end

---@type HomeAssistantModel
return {
	roles = { "light" },
	watchdog = "7d",
	capabilities = { "brightness", "colour_temp", "rgb" },
	ranges = {
		brightness = { min = 0, max = 255 },
		colour_temp = { min = 154, max = 370 },
	},

	encode = { light = gw.lib("home_assistant_light") },

	decode = function(entity)
		local state = STATES[entity.state]

		if state == nil then
			return {}
		end

		local attributes = entity.attributes or {}
		local colour = nil

		if attributes.color_mode ~= "color_temp" then
			colour = hex(attributes.rgb_color)
		end

		return {
			light = {
				state = state,
				brightness = attributes.brightness,
				color_temp = mireds(attributes.color_temp_kelvin),
				color = colour,
			},
		}
	end,
}
