package org.xyhan98.example;

import com.google.protobuf.InvalidProtocolBufferException;
import org.xyhan98.proto.Person;
import org.xyhan98.proto.ProcessedPerson;
import org.xyhan98.utils.LibraryUtil;

public class ProtoExample {

    static {
        LibraryUtil.loadLibrary();
    }

    private static native byte[] nativeProcess(byte[] personData);

    private static ProcessedPerson process(Person person) {
        byte[] input = person.toByteArray();
        byte[] output = nativeProcess(input);
        if (output == null) {
            throw new RuntimeException("[Java]: Rust layer failed to process data");
        }
        try {
            return ProcessedPerson.parseFrom(output);
        } catch (InvalidProtocolBufferException e) {
            e.printStackTrace();
            return null;
        }
    }

    public static void main(String[] args) {
        Person person = Person.newBuilder()
                .setName("Alice")
                .setId(1)
                .setEmail("alice@gmail.com")
                .setPhone("13123456789")
                .build();

        System.out.println("=== [Java] original person ===\n");
        System.out.println(person);

        ProcessedPerson processedPerson = process(person);
        System.out.println("\n=== [Java] processed person ===\n");
        System.out.println(processedPerson);
    }
}
