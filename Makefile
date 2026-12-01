DAY=$(shell date +%d)

update-tasks:
	@./update.sh ${DAY}

complete-tasks:
	@./complete.sh ${DAY}

create:
	cargo new day${DAY}
	@mkdir day${DAY}/src/bin
	@cp template.rs day${DAY}/src/bin/part1.rs
	@rm day${DAY}/src/main.rs
	@touch day${DAY}/src/testinput
	@touch day${DAY}/src/input
	@touch day${DAY}/notes.md

run-1:
	@cd day${DAY} && cargo run --bin part1 --quiet

run-2:
	@cd day${DAY} && cargo run --bin part2 --quiet

run:
	@echo "Part 1"
	@cd day${DAY} && cargo run --bin part1 --quiet
	@echo "Part 2"
	@cd day${DAY} && cargo run --bin part2 --quiet

part-2:
	@cp day${DAY}/src/bin/part1.rs day${DAY}/src/bin/part2.rs

push:
	@git pull
	@git add .
ifeq ($(PART),)
	@git commit -am "Completed Day ${DAY}"
else
	@git commit -am "Completed day ${DAY} part $(PART)"
endif
	@git push
