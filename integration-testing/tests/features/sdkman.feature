Feature: Test SDKMAN in a Docker container with Nushell

  Scenario: Verify SDKMAN installation and basic commands
    Given a Docker container with SDKMAN installed
    When I run "sdk version" in the container
    Then I should see the SDKMAN version

    # TODO Fix
    # When I run "sdk list java" in the container
    # Then I should see a list of available Java versions
    #
    # TODO Fix
    # When I run "sdk install java 8.0.292.hs-adpt" in the container
    # Then Java 8 should be installed
    #
    # TODO Fix
    # When I run "java -version" in the container
    # Then I should see the Java version 8.0.292

  Scenario: Verify SDKMAN bash completions
    Given a Docker container with SDKMAN installed
    When I write 'sdk <TAB>' in the container
    Then I should see NOT the SDKMAN subcommands

  Scenario: Verify Nushell sdk completions
    Given a Docker container with SDKMAN installed
    When I type 'sdk <TAB>' in Nushell
    Then I should see SDKMAN subcommand completions
