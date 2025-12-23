package main

import (
	"bufio"
	"fmt"
	"os"
	"os/exec"
	"strings"
	"unicode"
)

func main() {
	fmt.Println("=== Text Case Converter ===")
	fmt.Println("Available formats:")
	fmt.Println("  sc - Sentence case")
	fmt.Println("  lc - lower case")
	fmt.Println("  uc - UPPER CASE")
	fmt.Println("  cc - Capitalized Case")
	fmt.Println("  tc - Title Case")
	fmt.Println("  ac - aLtErNaTiNg CaSe")
	fmt.Println("  q  - Quit")
	fmt.Println()

	reader := bufio.NewReader(os.Stdin)

	for {
		// Get input text
		fmt.Print("Enter text to convert (or 'q' to quit): ")
		inputText, _ := reader.ReadString('\n')
		inputText = strings.TrimSpace(inputText)

		if strings.ToLower(inputText) == "q" {
			fmt.Println("Goodbye!")
			break
		}

		if inputText == "" {
			fmt.Println("No text entered. Please try again.\n")
			continue
		}

		// Get desired format
		fmt.Print("Enter format (sc/lc/uc/cc/tc/ac/q): ")
		format, _ := reader.ReadString('\n')
		format = strings.TrimSpace(strings.ToLower(format))

		if format == "q" {
			fmt.Println("Goodbye!")
			break
		}

		// Convert text based on format
		var output string
		switch format {
		case "sc":
			output = sentenceCase(inputText)
		case "lc":
			output = strings.ToLower(inputText)
		case "uc":
			output = strings.ToUpper(inputText)
		case "cc":
			output = capitalizedCase(inputText)
		case "tc":
			output = titleCase(inputText)
		case "ac":
			output = alternatingCase(inputText)
		default:
			fmt.Println("Invalid format. Please try again.\n")
			continue
		}

		fmt.Println("\nConverted text:")
		fmt.Println(output)

		// Copy to clipboard
		if err := copyToClipboard(output); err != nil {
			fmt.Printf("⚠ Could not copy to clipboard: %v\n\n", err)
		} else {
			fmt.Println("✓ Copied to clipboard!\n")
		}
	}
}

func sentenceCase(text string) string {
	var result strings.Builder
	newSentence := true

	for _, ch := range text {
		if newSentence && unicode.IsLetter(ch) {
			result.WriteRune(unicode.ToUpper(ch))
			newSentence = false
		} else {
			result.WriteRune(unicode.ToLower(ch))
		}

		if ch == '.' || ch == '!' || ch == '?' {
			newSentence = true
		}
	}

	return result.String()
}

func capitalizedCase(text string) string {
	words := strings.Fields(text)
	for i, word := range words {
		if len(word) > 0 {
			words[i] = strings.ToUpper(string(word[0])) + strings.ToLower(word[1:])
		}
	}
	return strings.Join(words, " ")
}

func titleCase(text string) string {
	smallWords := map[string]bool{
		"a": true, "an": true, "and": true, "as": true, "at": true,
		"but": true, "by": true, "for": true, "in": true, "of": true,
		"on": true, "or": true, "the": true, "to": true,
	}

	words := strings.Fields(text)
	for i, word := range words {
		lower := strings.ToLower(word)
		if i == 0 || !smallWords[lower] {
			if len(word) > 0 {
				words[i] = strings.ToUpper(string(word[0])) + strings.ToLower(word[1:])
			}
		} else {
			words[i] = lower
		}
	}
	return strings.Join(words, " ")
}

func alternatingCase(text string) string {
	var result strings.Builder
	for i, ch := range text {
		if i%2 == 0 {
			result.WriteRune(unicode.ToLower(ch))
		} else {
			result.WriteRune(unicode.ToUpper(ch))
		}
	}
	return result.String()
}

func copyToClipboard(text string) error {
	cmd := exec.Command("clip")
	stdin, err := cmd.StdinPipe()
	if err != nil {
		return err
	}

	if err := cmd.Start(); err != nil {
		return err
	}

	if _, err := stdin.Write([]byte(text)); err != nil {
		return err
	}

	if err := stdin.Close(); err != nil {
		return err
	}

	return cmd.Wait()
}
