library(ricemathuncertain)

room_length <- uncertain_new(4.00, 0.02)
room_width <- uncertain_new(3.00, 0.01)
area <- room_length * room_width
cat(sprintf("area: %.2f +/- %.4f\n", nominal(area), std_dev(area)))

diagonal <- sqrt(room_length^2 + room_width^2)
cat(sprintf("diagonal: %.2f +/- %.4f\n", nominal(diagonal), std_dev(diagonal)))

failure <- tryCatch(uncertain_new(1, -1), uncertain_error = function(e) e)
cat("error: ", conditionMessage(failure), "\n", sep = "")
