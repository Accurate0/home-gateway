local presence = {}

local DIRECTIONS = {
	{ pattern = "exit", mode = "away" },
	{ pattern = "leave", mode = "away" },
	{ pattern = "left", mode = "away" },
	{ pattern = "entry", mode = "home" },
	{ pattern = "enter", mode = "home" },
	{ pattern = "arriv", mode = "home" },
}

local function direction(trigger)
	local text = string.lower(json.encode(trigger))

	for _, candidate in ipairs(DIRECTIONS) do
		if string.find(text, candidate.pattern, 1, true) then
			return candidate.mode
		end
	end

	return nil
end

function presence.mode_for(body)
	local alarm = type(body) == "table" and body.alarm or nil
	local triggers = type(alarm) == "table" and alarm.triggers or nil

	if type(triggers) ~= "table" then
		return nil
	end

	for _, trigger in ipairs(triggers) do
		local mode = direction(trigger)

		if mode ~= nil then
			return mode
		end
	end

	return nil
end

function presence.protect()
	gw.log("protect geofence webhook: " .. (request.body or "<empty>"))

	local mode = presence.mode_for(request.json)

	if mode == nil then
		return { status = 422, body = "no geofence direction in the alarm triggers" }
	end

	workflow.set_mode(mode)

	return { status = 200, body = { mode = mode } }
end

return presence
