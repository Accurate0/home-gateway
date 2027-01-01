local lights = gw.lib("lights")
local purifier = gw.lib("purifier")

local movie = {}

local PURIFIER = "living-room-purifier"
local FLOOR_LAMP = "floor-lamp-living-room"
local TABLE_LAMP = "living-room-table-lamp"
local OCCUPANCY_TAG = "living-room-occupancy"
local TABLE_LAMP_DELAY = 5

local function lights_off(settings)
	workflow.step("occupancy", function()
		workflow.set_enabled(OCCUPANCY_TAG, "DISABLED")
	end, OCCUPANCY_TAG)

	workflow.step("lights_off", function()
		lights.all({ FLOOR_LAMP, TABLE_LAMP }, "OFF")
	end)

	workflow.step("purifier_quiet", function()
		purifier.quiet(PURIFIER, settings.purifier_lock_hours)
	end, PURIFIER)
end

local function dark(settings)
	if sun.is("night", settings.sunset_offset) then
		return true
	end

	gw.log("daytime, leaving the lamps off")
	return false
end

function movie.paused(settings)
	gw.log("movie paused: " .. event.item)

	if not dark(settings) then
		return
	end

	workflow.step("pause_light", function()
		light.set(FLOOR_LAMP, { state = "SET_BRIGHTNESS", value = settings.pause_brightness })
	end, FLOOR_LAMP)
end

local function stopped(settings)
	workflow.step("occupancy", function()
		workflow.set_enabled(OCCUPANCY_TAG, "ENABLED")
	end, OCCUPANCY_TAG)

	workflow.step("purifier_restore", function()
		purifier.release(PURIFIER)
	end, PURIFIER)

	if not dark(settings) then
		return
	end

	workflow.step("fade_up", function()
		if not light.is_on(FLOOR_LAMP) then
			light.set(FLOOR_LAMP, { state = "SET_BRIGHTNESS", value = 1 })
		end

		light.set(FLOOR_LAMP, { state = "INCREASE_BRIGHTNESS", value = settings.fade_rate })
	end, FLOOR_LAMP)

	gw.defer(TABLE_LAMP_DELAY, TABLE_LAMP .. " on", function()
		if light.is_on(TABLE_LAMP) then
			gw.log(TABLE_LAMP .. " is already on")
			return
		end

		light.set(TABLE_LAMP, { state = "ON" })
	end)
end

local handlers = {
	started = lights_off,
	resumed = lights_off,
	stopped = stopped,
}

function movie.playback(settings)
	local handler = handlers[event.state]

	if handler == nil then
		gw.log("no movie handling for jellyfin `" .. tostring(event.state) .. "`")
		return
	end

	gw.log("movie " .. event.state .. ": " .. event.item)

	handler(settings)
end

return movie
